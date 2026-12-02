use std::sync::Arc;

use axum::{Extension, Router, body::Body, http::StatusCode, response::IntoResponse, routing::get};
use axum_casbin::CasbinAxumLayer;
use chrono::Local;
use http::{HeaderValue, Method, Request, header};
use server_config::Config;
use server_constant::definition::Audience;
use server_core::sign::{ApiKeyValidation, api_key_middleware};
use server_core::web::{RequestId, RequestIdLayer, operation_log::OperationLogLayer};
use server_global::global::{clear_routes, get_collected_routes, get_config};
use server_middleware::{app_jwt_auth_middleware, jwt_auth_middleware};
use server_router::admin::{
    AdminDashboardRouter, AdminSystemConfigRouter, CustomerRouter, ScheduledTaskRouter,
    SysAccessKeyRouter, SysAuthenticationRouter, SysDomainRouter, SysEndpointRouter,
    SysLoginLogRouter, SysMenuRouter, SysOperationLogRouter, SysOrganizationRouter, SysRoleRouter,
    SysUserRouter, SystemLogRouter,
};
use server_router::app::{
    AccountRouter, AuthRouter, init_protected_router, init_public_router, register_routes,
};
use server_service::NotificationService;
use server_service::app::{
    self, create_default_account_deletion_service,
    create_default_verification_service_with_notification,
};
use server_service::{
    SysEndpoint,
    admin::{
        SysAuthService, SysAuthorizationService, TEndpointService,
        create_default_access_key_service, create_default_auth_service,
        create_default_authorization_service, create_default_customer_service,
        create_default_dashboard_service, create_default_domain_service,
        create_default_endpoint_service, create_default_login_log_service,
        create_default_menu_service, create_default_operation_log_service,
        create_default_organization_service, create_default_role_service,
        create_default_scheduled_task_record_service, create_default_system_config_service,
        create_default_system_log_service, create_default_user_service,
    },
};
#[cfg(debug_assertions)]
use tower_http::cors::Any;
use tower_http::cors::{AllowOrigin, CorsLayer};
use tower_http::trace::TraceLayer;
use tracing::info_span;

use crate::{InitResult, initialize_casbin, project_error, project_info};

#[derive(Clone)]
pub enum Services<T: Send + Sync + 'static> {
    None(std::marker::PhantomData<T>),
    Single(Arc<T>),
}

async fn apply_layers<T: Send + Sync + 'static>(
    router: Router,
    services: Services<T>,
    need_casbin: bool,
    need_auth: bool,
    api_validation: Option<ApiKeyValidation>,
    casbin: Option<CasbinAxumLayer>,
    audience: Audience,
) -> Router {
    let mut router = match services {
        Services::None(_) => router,
        Services::Single(service) => router.layer(Extension(service)),
    };

    router = router.layer(
        TraceLayer::new_for_http().make_span_with(|request: &Request<Body>| {
            let request_id = request
                .extensions()
                .get::<RequestId>()
                .map(ToString::to_string)
                .unwrap_or_else(|| "unknown".into());
            info_span!(
                "[rust-web-template] >>>>>> request",
                id = %request_id,
                method = %request.method(),
                uri = %request.uri(),
            )
        }),
    );

    if need_casbin && let Some(casbin) = casbin {
        router = router.layer(Extension(casbin.clone())).layer(casbin);
    }

    // 后台写操作审计：置于鉴权之后、Casbin 之前，
    // 既拿得到操作人信息，也能记录被拒绝（403）的越权请求
    if matches!(audience, Audience::ManagementPlatform) {
        router = router.layer(OperationLogLayer::new(true));
    }

    if let Some(validation) = api_validation {
        router = router.layer(axum::middleware::from_fn(move |req, next| {
            api_key_middleware(validation.clone(), req, next)
        }));
    }

    if need_auth {
        router = router.layer(axum::middleware::from_fn(move |req, next| {
            jwt_auth_middleware(req, next, audience.as_str())
        }));
    }

    // RequestId 放在最外层，保证其下游（含审计日志）都能取到
    router.layer(RequestIdLayer)
}

pub async fn initialize_router() -> InitResult<Router> {
    clear_routes().await;

    let admin_router = initialize_admin_router().await;
    let app_router = initialize_app_router().await;

    // 合并 admin 和 app 路由，并挂载无需鉴权的健康检查端点
    let router = admin_router
        .merge(app_router)
        .route("/health", get(health_check))
        .fallback(handler_404);

    Ok(router.layer(build_cors_layer().await))
}

/// 构建 CORS 层
///
/// release 构建（生产 / 测试）必须配置明确的页面来源；debug 构建没有配置时
/// 保持宽松，方便本机直接访问 API。CORS 层要套在 router 最外层，
/// 这样预检请求不会被 JWT / Casbin 提前拦掉，401/403 响应也能带上 CORS 头。
async fn build_cors_layer() -> CorsLayer {
    let cors_config = get_config::<Config>()
        .await
        .and_then(|config| config.cors.clone());

    let (allowed_origins, max_age_seconds) = match cors_config {
        Some(config) => (config.allowed_origins, config.max_age_seconds),
        None => (Vec::new(), 600),
    };

    if allowed_origins.is_empty() {
        #[cfg(debug_assertions)]
        {
            project_info!("Development mode: CORS allows any origin");
            return CorsLayer::new()
                .allow_origin(Any)
                .allow_methods(Any)
                .allow_headers(Any);
        }

        #[cfg(not(debug_assertions))]
        {
            panic!("生产/测试构建必须配置 cors.allowed_origins（页面域名白名单）");
        }
    }

    cors_layer_from_origins(&allowed_origins, max_age_seconds)
}

fn cors_layer_from_origins(allowed_origins: &[String], max_age_seconds: u64) -> CorsLayer {
    let origins = allowed_origins
        .iter()
        .map(|origin| {
            origin
                .parse::<HeaderValue>()
                .unwrap_or_else(|_| panic!("cors.allowed_origins 包含非法来源：{origin}"))
        })
        .collect::<Vec<_>>();

    CorsLayer::new()
        .allow_origin(AllowOrigin::list(origins))
        .allow_methods([
            Method::GET,
            Method::POST,
            Method::PUT,
            Method::PATCH,
            Method::DELETE,
            Method::HEAD,
            Method::OPTIONS,
        ])
        .allow_headers([header::AUTHORIZATION, header::CONTENT_TYPE, header::ACCEPT])
        .max_age(std::time::Duration::from_secs(max_age_seconds))
}

async fn initialize_admin_router() -> Router {
    project_info!("Initializing admin router");

    let app_config = get_config::<Config>().await.unwrap();
    let casbin_layer = initialize_casbin(
        "server/resources/rbac_model.conf",
        app_config.root_database.url.as_str(),
    )
    .await
    .unwrap();

    // 初始化验证器
    // 根据是否配置了 Redis 来选择 nonce 存储实现
    let nonce_store_factory = if crate::redis_initialization::get_primary_redis()
        .await
        .is_some()
    {
        // 如果 Redis 可用，使用 Redis 作为 nonce 存储
        project_info!("Using Redis for nonce storage");
        server_core::sign::create_redis_nonce_store_factory("api_key")
    } else {
        // 否则使用内存存储
        project_info!("Using memory for nonce storage");
        server_core::sign::create_memory_nonce_store_factory()
    };

    server_core::sign::init_validators_with_nonce_store(None, nonce_store_factory.clone()).await;

    let audience = Audience::ManagementPlatform;
    let casbin = Some(casbin_layer);
    let mut app = Router::new();

    #[allow(clippy::too_many_arguments)]
    async fn merge_router<T: Send + Sync + 'static>(
        app: &mut Router,
        router: Router,
        service: Option<Arc<T>>,
        need_casbin: bool,
        need_auth: bool,
        api_validation: Option<ApiKeyValidation>,
        casbin: Option<CasbinAxumLayer>,
        audience: Audience,
    ) {
        let services = match service {
            None => Services::None(std::marker::PhantomData),
            Some(s) => Services::Single(s),
        };
        let new_router = apply_layers(
            router,
            services,
            need_casbin,
            need_auth,
            api_validation,
            casbin,
            audience,
        )
        .await;
        *app = std::mem::take(app).merge(new_router);
    }

    merge_router(
        &mut app,
        SysAuthenticationRouter::init_authentication_router().await,
        Some(Arc::new(create_default_auth_service())),
        false,
        false,
        None,
        casbin.clone(),
        audience,
    )
    .await;

    let auth_router = SysAuthenticationRouter::init_authorization_router()
        .await
        .layer(Extension(
            Arc::new(create_default_auth_service()) as Arc<SysAuthService>
        ))
        .layer(Extension(
            Arc::new(create_default_authorization_service()) as Arc<SysAuthorizationService>
        ));

    merge_router(
        &mut app,
        auth_router,
        None::<Arc<()>>,
        true,
        true,
        None,
        casbin.clone(),
        audience,
    )
    .await;

    merge_router(
        &mut app,
        SysAuthenticationRouter::init_protected_router().await,
        Some(Arc::new(create_default_auth_service())),
        false,
        true,
        None,
        casbin.clone(),
        audience,
    )
    .await;

    merge_router(
        &mut app,
        SysMenuRouter::init_menu_router().await,
        Some(Arc::new(create_default_menu_service())),
        false,
        false,
        None,
        casbin.clone(),
        audience,
    )
    .await;

    merge_router(
        &mut app,
        SysMenuRouter::init_protected_menu_router().await,
        Some(Arc::new(create_default_menu_service())),
        true,
        true,
        None,
        casbin.clone(),
        audience,
    )
    .await;

    merge_router(
        &mut app,
        SysUserRouter::init_user_router().await,
        Some(Arc::new(create_default_user_service())),
        true,
        true,
        None,
        casbin.clone(),
        audience,
    )
    .await;
    merge_router(
        &mut app,
        SysDomainRouter::init_domain_router().await,
        Some(Arc::new(create_default_domain_service())),
        true,
        true,
        None,
        casbin.clone(),
        audience,
    )
    .await;
    merge_router(
        &mut app,
        SysRoleRouter::init_role_router().await,
        Some(Arc::new(create_default_role_service())),
        true,
        true,
        None,
        casbin.clone(),
        audience,
    )
    .await;
    merge_router(
        &mut app,
        SysEndpointRouter::init_endpoint_router().await,
        Some(Arc::new(create_default_endpoint_service())),
        true,
        true,
        None,
        casbin.clone(),
        audience,
    )
    .await;
    merge_router(
        &mut app,
        SysAccessKeyRouter::init_access_key_router().await,
        Some(Arc::new(create_default_access_key_service())),
        true,
        true,
        None,
        casbin.clone(),
        audience,
    )
    .await;
    merge_router(
        &mut app,
        SysLoginLogRouter::init_login_log_router().await,
        Some(Arc::new(create_default_login_log_service())),
        true,
        true,
        None,
        casbin.clone(),
        audience,
    )
    .await;
    merge_router(
        &mut app,
        SysOperationLogRouter::init_operation_log_router().await,
        Some(Arc::new(create_default_operation_log_service())),
        true,
        true,
        None,
        casbin.clone(),
        audience,
    )
    .await;

    merge_router(
        &mut app,
        SystemLogRouter::init_system_log_router().await,
        Some(Arc::new(create_default_system_log_service())),
        true,
        true,
        None,
        casbin.clone(),
        audience,
    )
    .await;

    merge_router(
        &mut app,
        CustomerRouter::init_customer_router().await,
        Some(Arc::new(create_default_customer_service())),
        true,
        true,
        None,
        casbin.clone(),
        audience,
    )
    .await;

    merge_router(
        &mut app,
        AdminSystemConfigRouter::init_system_config_router().await,
        Some(Arc::new(create_default_system_config_service())),
        true,
        true,
        None,
        casbin.clone(),
        audience,
    )
    .await;

    merge_router(
        &mut app,
        AdminDashboardRouter::init_dashboard_router().await,
        Some(Arc::new(create_default_dashboard_service())),
        true,
        true,
        None,
        casbin.clone(),
        audience,
    )
    .await;

    merge_router(
        &mut app,
        ScheduledTaskRouter::init_scheduled_task_router().await,
        Some(Arc::new(create_default_scheduled_task_record_service())),
        true,
        true,
        None,
        casbin.clone(),
        audience,
    )
    .await;

    merge_router(
        &mut app,
        SysOrganizationRouter::init_organization_router().await,
        Some(Arc::new(create_default_organization_service())),
        false,
        false,
        None,
        casbin.clone(),
        audience,
    )
    .await;

    process_collected_routes().await;
    project_info!("Admin router initialization completed");

    app
}

async fn initialize_app_router() -> Router {
    project_info!("Initializing app router");

    let mut app = Router::new();

    // 初始化 Auth 路由
    let auth_router = AuthRouter;
    let auth_service = Arc::new(app::create_default_auth_service(Arc::new(
        create_default_verification_service_with_notification(Arc::new(
            NotificationService::from_global_config()
                .await
                .expect("initialize notification service failed"),
        ))
        .await
        .expect("initialize verification service failed"),
    )));

    // APP 路由 - 公开路由（不需要认证）
    let public_router = init_public_router(&auth_router);
    app = app.merge(public_router.layer(Extension(auth_service.clone())));
    // APP 路由 - 受保护路由（需要认证）
    let protected_router = init_protected_router(&auth_router);
    app = app.merge(
        protected_router
            .layer(Extension(auth_service))
            .layer(axum::middleware::from_fn(app_jwt_auth_middleware)),
    );
    // 注册 APP 路由信息
    register_routes(auth_router).await;

    // 初始化账号注销路由（7 天冻结期）
    let account_router = AccountRouter;
    let account_service = Arc::new(create_default_account_deletion_service());
    app = app.merge(
        init_protected_router(&account_router)
            .layer(Extension(account_service))
            .layer(axum::middleware::from_fn(app_jwt_auth_middleware)),
    );
    register_routes(account_router).await;

    project_info!("App router initialization completed");

    app
}

async fn handler_404() -> impl IntoResponse {
    (StatusCode::NOT_FOUND, "404 Not Found")
}

async fn health_check() -> impl IntoResponse {
    (StatusCode::OK, "ok")
}

async fn process_collected_routes() {
    let routes = get_collected_routes().await;
    let endpoints: Vec<SysEndpoint> = routes
        .into_iter()
        .map(|route| {
            let resource = route.path.split('/').nth(1).unwrap_or("").to_string();
            SysEndpoint {
                id: generate_id(&route.path, route.method.as_ref()),
                path: route.path.clone(),
                method: route.method.to_string(),
                action: "rw".to_string(),
                resource,
                controller: route.service_name,
                summary: Some(route.summary),
                created_at: Local::now().naive_local(),
                updated_at: None,
            }
        })
        .collect();

    let endpoint_service = create_default_endpoint_service();
    match endpoint_service.sync_endpoints(endpoints).await {
        Ok(_) => {
            project_info!("Endpoints synced successfully")
        },
        Err(e) => {
            project_error!("Failed to sync endpoints: {:?}", e)
        },
    }
}

fn generate_id(path: &str, method: &str) -> String {
    use std::{
        collections::hash_map::DefaultHasher,
        hash::{Hash, Hasher},
    };

    let mut hasher = DefaultHasher::new();
    format!("{}{}", path, method).hash(&mut hasher);
    format!("{:x}", hasher.finish())
}

#[cfg(test)]
mod cors_tests {
    use super::*;
    use axum::{body::Body, routing::post};
    use tower::ServiceExt;

    fn test_app() -> Router {
        Router::new()
            .route("/app/v1/auth/login", post(|| async { "ok" }))
            .layer(cors_layer_from_origins(
                &["https://www.example.com".to_string()],
                600,
            ))
    }

    #[tokio::test]
    async fn preflight_allows_configured_origin() {
        let response = test_app()
            .oneshot(
                Request::builder()
                    .method(Method::OPTIONS)
                    .uri("/app/v1/auth/login")
                    .header(header::ORIGIN, "https://www.example.com")
                    .header(header::ACCESS_CONTROL_REQUEST_METHOD, "POST")
                    .header(
                        header::ACCESS_CONTROL_REQUEST_HEADERS,
                        "authorization,content-type",
                    )
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();

        assert!(response.status().is_success());
        assert_eq!(
            response
                .headers()
                .get(header::ACCESS_CONTROL_ALLOW_ORIGIN)
                .unwrap(),
            "https://www.example.com"
        );
        let allowed_headers = response
            .headers()
            .get(header::ACCESS_CONTROL_ALLOW_HEADERS)
            .unwrap()
            .to_str()
            .unwrap();
        assert!(allowed_headers.contains("authorization"));
        assert!(allowed_headers.contains("content-type"));
        assert_eq!(
            response
                .headers()
                .get(header::ACCESS_CONTROL_MAX_AGE)
                .unwrap(),
            "600"
        );
    }

    #[tokio::test]
    async fn preflight_rejects_unknown_origin() {
        let response = test_app()
            .oneshot(
                Request::builder()
                    .method(Method::OPTIONS)
                    .uri("/app/v1/auth/login")
                    .header(header::ORIGIN, "https://evil.example")
                    .header(header::ACCESS_CONTROL_REQUEST_METHOD, "POST")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();

        assert!(
            response
                .headers()
                .get(header::ACCESS_CONTROL_ALLOW_ORIGIN)
                .is_none()
        );
    }
}
