use std::{
    collections::HashMap,
    convert::Infallible,
    net::SocketAddr,
    task::{Context, Poll},
};

use axum::{
    body::{Body, Bytes},
    extract::{ConnectInfo, Request},
    response::Response,
};
use bytes::BytesMut;
use chrono::Local;
use futures::{StreamExt, future::BoxFuture};
use http::{Extensions, HeaderMap, Uri};
use serde_json::Value;
use server_constant::definition::consts::SystemEvent;
use server_global::global::{self, OperationLogContext};
use tower_layer::Layer;
use tower_service::Service;

use super::{RequestId, auth::User};

const USER_AGENT_HEADER: &str = "user-agent";
const UNKNOWN_REQUEST_ID: &str = "unknown";
const DEFAULT_BODY_CAPACITY: usize = 1024 * 16; // 16KB 默认缓冲区大小

#[derive(Clone)]
pub struct OperationLogLayer {
    pub enabled: bool,
}

impl OperationLogLayer {
    pub fn new(enabled: bool) -> Self {
        Self { enabled }
    }
}

impl<S> Layer<S> for OperationLogLayer
where
    S: Service<Request<Body>, Response = Response<Body>, Error = Infallible>
        + Send
        + Clone
        + 'static,
{
    type Service = OperationLogMiddleware<S>;

    fn layer(&self, service: S) -> Self::Service {
        OperationLogMiddleware {
            inner: service,
            enabled: self.enabled,
        }
    }
}

#[derive(Clone)]
pub struct OperationLogMiddleware<S> {
    inner: S,
    enabled: bool,
}

impl<S> Service<Request<Body>> for OperationLogMiddleware<S>
where
    S: Service<Request<Body>, Response = Response<Body>, Error = Infallible>
        + Send
        + Clone
        + 'static,
    S::Future: Send + 'static,
{
    type Error = Infallible;
    type Future = BoxFuture<'static, Result<Self::Response, Self::Error>>;
    type Response = Response<Body>;

    fn poll_ready(&mut self, cx: &mut Context<'_>) -> Poll<Result<(), Self::Error>> {
        self.inner.poll_ready(cx)
    }

    fn call(&mut self, req: Request<Body>) -> Self::Future {
        if !self.enabled {
            let mut inner = self.inner.clone();
            return Box::pin(async move { inner.call(req).await });
        }

        let mut inner = self.inner.clone();
        Box::pin(async move {
            let start_time = Local::now().naive_local();
            let (parts, body) = req.into_parts();
            let method = parts.method.clone();
            let uri = parts.uri.clone();

            // 只审计后台的写操作；认证类接口涉及口令，交由登录日志覆盖
            if !should_audit(method.as_str(), &uri) {
                return inner.call(Request::from_parts(parts, body)).await;
            }

            let (user_id, username, domain) = get_user_info(&parts.extensions);
            let request_id = parts
                .extensions
                .get::<RequestId>()
                .map(ToString::to_string)
                .unwrap_or_else(|| UNKNOWN_REQUEST_ID.to_string());
            let ip = get_client_ip(&parts.extensions, &parts.headers);
            let user_agent = get_user_agent(&parts.headers);
            let params = parse_query_params(&parts.uri);
            let (module_name, description) = resolve_route_meta(&method, uri.path()).await;

            // 完整缓冲请求体后再转发，避免大请求体被截断导致下游解析失败
            let bytes = buffer_body(body).await.unwrap_or_default();
            let mut body_json = parse_json_limited(&bytes, MAX_RECORDED_PAYLOAD);

            let req = Request::from_parts(parts, Body::from(bytes.clone()));
            let response = inner.call(req).await?;

            let (mut response_parts, response_body) = response.into_parts();
            let response_bytes = buffer_body(response_body).await.unwrap_or_default();
            let mut response_json = parse_json_limited(&response_bytes, MAX_RECORDED_PAYLOAD);

            let mut params = params;
            mask_sensitive(&mut params);
            mask_sensitive(&mut body_json);
            mask_sensitive(&mut response_json);

            let end_time = Local::now().naive_local();
            let duration = (end_time - start_time).num_milliseconds() as i32;

            let context = OperationLogContext {
                user_id,
                username,
                domain,
                module_name,
                description,
                request_id,
                method: method.to_string(),
                url: uri.to_string(),
                ip,
                user_agent,
                params,
                body: body_json,
                response: response_json,
                start_time,
                end_time,
                duration,
                created_at: start_time,
            };

            // 上下文随响应扩展返回（扩展不会被序列化到客户端），
            // 便于调用方与测试读取；落库消费方通过事件获取同一份数据。
            response_parts.extensions.insert(context.clone());
            global::send_dyn_event(
                SystemEvent::AuditOperationLoggedEvent.as_ref(),
                Box::new(context),
            );

            Ok(Response::from_parts(
                response_parts,
                Body::from(response_bytes),
            ))
        })
    }
}

/// 缓冲请求体，带容量限制
///
/// # 参数
/// * `body` - 请求体，类型为 axum 的 Body
///
/// # 返回值
/// * `Result<Bytes, Box<dyn std::error::Error + Send + Sync>>` -
///   成功返回缓冲的字节数据，失败返回错误
///
/// # 错误
/// * 当读取请求体流失败时返回错误
#[inline]
async fn buffer_body(body: Body) -> Result<Bytes, Box<dyn std::error::Error + Send + Sync>> {
    let mut bytes = BytesMut::with_capacity(DEFAULT_BODY_CAPACITY);

    let mut stream = body.into_data_stream();
    while let Some(chunk) = stream.next().await {
        let chunk = chunk?;
        bytes.extend_from_slice(&chunk);
    }

    Ok(bytes.freeze())
}

/// 需要审计的请求方法：仅写操作
const AUDITED_METHODS: [&str; 4] = ["POST", "PUT", "PATCH", "DELETE"];

/// 不参与操作审计的路径前缀（认证接口涉及口令）
const AUDIT_EXEMPT_PREFIXES: [&str; 1] = ["/admin/auth"];

/// 单条日志最多留存的请求/响应体大小，超出只记元数据
const MAX_RECORDED_PAYLOAD: usize = 64 * 1024;

/// 是否对该请求做操作审计
fn should_audit(method: &str, uri: &Uri) -> bool {
    AUDITED_METHODS.contains(&method)
        && !AUDIT_EXEMPT_PREFIXES
            .iter()
            .any(|prefix| uri.path().starts_with(prefix))
}

/// 路径前缀 → 业务模块名，前者优先匹配更长的前缀
const MODULE_RULES: [(&str, &str); 15] = [
    ("/admin/system-config", "系统配置"),
    ("/admin/system-log", "系统日志"),
    ("/admin/scheduled-task", "定时任务"),
    ("/admin/dashboard", "系统概览"),
    ("/admin/api-endpoint", "接口权限"),
    ("/admin/organization", "组织管理"),
    ("/admin/access-key", "访问密钥"),
    ("/admin/authorization", "角色授权"),
    ("/admin/operation-log", "操作日志"),
    ("/admin/login-log", "登录日志"),
    ("/admin/customer", "用户管理"),
    ("/admin/domain", "域管理"),
    ("/admin/route", "菜单/路由管理"),
    ("/admin/role", "角色管理"),
    ("/admin/user", "系统账号"),
];

/// 根据注册的路由清单解析「模块 / 描述」
async fn resolve_route_meta(method: &http::Method, path: &str) -> (String, String) {
    let routes = server_global::global::get_collected_routes().await;

    let matched = routes
        .iter()
        .filter(|route| route.method == *method && path_matches(&route.path, path))
        .max_by_key(|route| route.path.len());

    match matched {
        Some(route) => (
            module_of(path)
                .unwrap_or(route.service_name.as_str())
                .to_string(),
            route.summary.clone(),
        ),
        None => (
            module_of(path).unwrap_or_default().to_string(),
            String::new(),
        ),
    }
}

/// 模块名映射，未命中返回 None
fn module_of(path: &str) -> Option<&'static str> {
    MODULE_RULES
        .iter()
        .find(|(prefix, _)| path.starts_with(prefix))
        .map(|(_, module)| *module)
}

/// 路径模板匹配，支持 `{id}` 形式的占位段
fn path_matches(pattern: &str, path: &str) -> bool {
    let pattern = pattern.trim_end_matches('/');
    let path = path.trim_end_matches('/');

    let pattern_segments: Vec<&str> = pattern.split('/').collect();
    let path_segments: Vec<&str> = path.split('/').collect();

    pattern_segments.len() == path_segments.len()
        && pattern_segments
            .iter()
            .zip(path_segments.iter())
            .all(|(expected, actual)| expected.starts_with('{') || expected == actual)
}

/// 敏感字段名，命中后以 `***` 落库
const SENSITIVE_KEYS: [&str; 12] = [
    "password",
    "old_password",
    "new_password",
    "confirm_password",
    "access_token",
    "refresh_token",
    "token",
    "secret",
    "secret_key",
    "access_key_secret",
    "private_key",
    "authorization",
];

/// 对请求/响应 JSON 做敏感字段脱敏
fn mask_sensitive(value: &mut Option<Value>) {
    if let Some(value) = value.as_mut() {
        mask_value(value);
    }
}

fn mask_value(value: &mut Value) {
    match value {
        Value::Object(map) => {
            for (key, child) in map.iter_mut() {
                let lowered = key.to_ascii_lowercase();
                if SENSITIVE_KEYS.contains(&lowered.as_str()) {
                    *child = Value::String("***".to_string());
                } else {
                    mask_value(child);
                }
            }
        },
        Value::Array(items) => items.iter_mut().for_each(mask_value),
        _ => {},
    }
}

/// 在大小上限内解析 JSON，超限则只记元数据
fn parse_json_limited(bytes: &[u8], limit: usize) -> Option<Value> {
    if bytes.is_empty() || bytes.len() > limit {
        return None;
    }
    serde_json::from_slice(bytes).ok()
}
/// 从请求头获取用户代理
///
/// # 参数
/// * `headers` - HTTP 请求头映射
///
/// # 返回值
/// * `Option<String>` - 成功返回用户代理字符串，未找到或解析失败返回 None
#[inline(always)]
fn get_user_agent(headers: &HeaderMap) -> Option<String> {
    headers
        .get(USER_AGENT_HEADER)
        .and_then(|v| v.to_str().ok())
        .map(str::to_owned)
}

/// 获取客户端 IP，优先使用代理头，无法获取时回退到连接信息
///
/// # 参数
/// * `extensions` - 请求扩展
/// * `headers` - HTTP 请求头映射
///
/// # 返回值
/// * `String` - 客户端 IP 地址字符串
#[inline(always)]
fn get_client_ip(extensions: &Extensions, headers: &HeaderMap) -> String {
    use std::net::IpAddr;

    let header_ip = super::util::ClientIp::get_real_ip(headers);
    if header_ip != "unknown" {
        return header_ip;
    }

    if let Some(ConnectInfo(addr)) = extensions.get::<ConnectInfo<SocketAddr>>() {
        return match addr.ip() {
            IpAddr::V4(ip) => ip.to_string(),
            IpAddr::V6(ip) => ip.to_string(),
        };
    }

    super::util::ClientIp::get_real_ip(headers)
}

/// 从扩展中获取用户信息元组
///
/// # 参数
/// * `extensions` - 请求扩展
///
/// # 返回值
/// * `(Option<String>, Option<String>, Option<String>)` - (用户ID, 用户名,
///   域名) 的元组
#[inline(always)]
fn get_user_info(extensions: &Extensions) -> (Option<String>, Option<String>, Option<String>) {
    let Some(user) = extensions.get::<User>() else {
        return Default::default();
    };

    (
        Some(user.user_id()),
        Some(user.username()),
        Some(user.domain()),
    )
}

/// 解析 URI 查询参数为 JSON 值
///
/// # 参数
/// * `uri` - HTTP 请求 URI
///
/// # 返回值
/// * `Option<Value>` - 成功返回解析后的 JSON 值，失败返回 None
#[inline(always)]
fn parse_query_params(uri: &Uri) -> Option<Value> {
    let query = uri.query()?;

    if query.is_empty() {
        return Some(Value::Object(Default::default()));
    }

    let capacity = query.matches('&').count() + 1;
    let mut params = HashMap::with_capacity(capacity);

    form_urlencoded::parse(query.as_bytes())
        .into_owned()
        .for_each(|(k, v)| {
            params.insert(k, v);
        });

    serde_json::to_value(params).ok()
}

#[cfg(test)]
mod tests {
    use std::convert::Infallible;

    use axum::{
        body::{Body, HttpBody},
        http::{Method, Request, StatusCode},
    };
    use serde_json::json;

    use super::*;
    use crate::web::auth::{Claims, User};

    /// 创建测试用户
    fn create_test_user() -> User {
        let claims = Claims::new(
            "test-user".to_string(),
            "test-aud".to_string(),
            "test".to_string(),
            vec!["admin".to_string()],
            "test-domain".to_string(),
            None,
        );
        User::from(claims)
    }

    /// 创建测试请求
    fn create_request(method: Method, uri: &str, body: Option<Value>) -> Request<Body> {
        let mut builder = Request::builder()
            .method(method)
            .uri(uri)
            .header("user-agent", "test-agent")
            .header("X-Real-IP", "192.168.1.1")
            .extension(create_test_user());

        if body.is_some() {
            builder = builder.header("content-type", "application/json");
        }

        builder
            .body(match body {
                Some(json) => Body::from(serde_json::to_vec(&json).unwrap()),
                None => Body::empty(),
            })
            .unwrap()
    }

    /// 从响应扩展中取出审计上下文并校验
    fn assert_context(
        response: &Response<Body>,
        method: &str,
        uri: &str,
        params: Option<Value>,
        body: Option<Value>,
    ) {
        let ctx = response
            .extensions()
            .get::<OperationLogContext>()
            .expect("响应扩展中应包含审计上下文")
            .clone();
        println!("Verification context: {} {}", method, uri);
        println!("Arguments: {:?}", params);
        println!("Request body: {:?}", body);

        assert_eq!(ctx.method, method);
        assert_eq!(ctx.url, uri);
        assert_eq!(ctx.params, params);
        assert_eq!(ctx.body, body);
        assert_eq!(ctx.user_agent, Some("test-agent".to_string()));
        assert_eq!(ctx.ip, "192.168.1.1");
        assert_eq!(ctx.user_id, Some("test-user".to_string()));
    }

    #[tokio::test]
    async fn test_operation_log_completeness() {
        let test_cases = vec![
            // 基础场景（仅写操作会被审计）
            (Method::POST, "/test", None, Some(json!({"data": "test"}))),
            (Method::POST, "/test", None, Some(json!({}))), // 空请求体
            // 复杂场景
            (
                Method::POST,
                "/test?a=1&b=2",
                Some(json!({"a": "1", "b": "2"})),
                Some(json!({"nested": {"data": "test"}})),
            ),
            // 特殊字符场景
            (
                Method::POST,
                "/test?key=hello%20world",
                Some(json!({"key": "hello world"})),
                None,
            ),
            // 其他 HTTP 方法
            (
                Method::PUT,
                "/test?type=update",
                Some(json!({"type": "update"})),
                Some(json!({"status": "done"})),
            ),
            (Method::DELETE, "/test/123", None, None),
            (Method::PATCH, "/test", None, Some(json!({"op": "replace"}))),
        ];

        let service = tower::service_fn(|_req: Request<Body>| async move {
            Ok::<_, Infallible>(Response::new(Body::from("ok")))
        });

        for (method, uri, params, body) in test_cases {
            println!("\n▶ Test scenario: {} {}", method, uri);
            if let Some(p) = &params {
                println!("  Query parameters: {}", p);
            }
            if let Some(b) = &body {
                println!("  Request body: {}", b);
            }

            let mut middleware = OperationLogMiddleware {
                inner: service,
                enabled: true,
            };

            let request = create_request(method.clone(), uri, body.clone());
            let response = middleware.call(request).await.unwrap();

            assert_context(&response, method.as_ref(), uri, params, body);
        }
    }

    #[tokio::test]
    async fn test_reads_and_auth_paths_are_not_audited() {
        let service = tower::service_fn(|_req: Request<Body>| async move {
            Ok::<_, Infallible>(Response::new(Body::from("ok")))
        });

        let cases = vec![
            (Method::GET, "/admin/customer"),
            (Method::GET, "/admin/system-log"),
            (Method::GET, "/admin/system-log?cursor=s%3Dabc"),
            (Method::HEAD, "/admin/customer"),
            (Method::OPTIONS, "/admin/customer"),
            (Method::POST, "/admin/auth/login"),
        ];

        for (method, uri) in cases {
            let mut middleware = OperationLogMiddleware {
                inner: service,
                enabled: true,
            };

            let request = create_request(method.clone(), uri, Some(json!({"password": "p"})));
            let response = middleware.call(request).await.unwrap();

            assert!(
                response.extensions().get::<OperationLogContext>().is_none(),
                "{method} {uri} 不应被审计"
            );
        }
    }

    #[test]
    fn test_path_matches_and_module_of() {
        assert!(path_matches(
            "/admin/customer/{id}/status",
            "/admin/customer/12/status"
        ));
        assert!(path_matches(
            "/admin/system-config",
            "/admin/system-config/"
        ));
        assert!(!path_matches(
            "/admin/customer/{id}",
            "/admin/customer/12/status"
        ));

        assert_eq!(module_of("/admin/customer/12"), Some("用户管理"));
        assert_eq!(module_of("/admin/route/tree"), Some("菜单/路由管理"));
        assert_eq!(module_of("/admin/system-config"), Some("系统配置"));
        assert_eq!(module_of("/admin/scheduled-task/records"), Some("定时任务"));
        assert_eq!(module_of("/admin/unknown"), None);
    }

    #[test]
    fn test_client_ip_reads_connect_info_extension() {
        let mut extensions = Extensions::new();
        extensions.insert(ConnectInfo(
            "192.168.1.20:54321".parse::<SocketAddr>().unwrap(),
        ));

        assert_eq!(
            get_client_ip(&extensions, &HeaderMap::new()),
            "192.168.1.20"
        );
    }

    #[tokio::test]
    async fn test_sensitive_fields_are_masked() {
        let mut payload = Some(json!({
            "username": "admin",
            "password": "p@ssw0rd",
            "nested": { "access_token": "token-value" },
            "list": [{ "secret_key": "k" }],
        }));

        mask_sensitive(&mut payload);

        assert_eq!(
            payload.unwrap(),
            json!({
                "username": "admin",
                "password": "***",
                "nested": { "access_token": "***" },
                "list": [{ "secret_key": "***" }],
            })
        );
    }

    #[tokio::test]
    async fn test_operation_log_error_cases() {
        println!("\n=== Testing Error Cases ===");

        let service = tower::service_fn(|req: Request<Body>| async move {
            // 检查请求体大小
            let content_length = req
                .headers()
                .get("content-length")
                .and_then(|v| v.to_str().ok())
                .and_then(|v| v.parse::<usize>().ok())
                .unwrap_or(0);

            if content_length > DEFAULT_BODY_CAPACITY * 2 {
                Ok(Response::builder()
                    .status(StatusCode::BAD_REQUEST)
                    .body(Body::from("Request body too large"))
                    .unwrap())
            } else {
                Ok(Response::new(Body::from("ok")))
            }
        });

        let test_cases = vec![(
            Method::POST,
            "/test",
            Some(json!({
                "large": "x".repeat(DEFAULT_BODY_CAPACITY * 3)
            })),
            StatusCode::BAD_REQUEST,
        )];

        for (method, uri, body, expected_status) in test_cases {
            println!("\n▶ Test error scenario: {:?}", expected_status);

            let mut middleware = OperationLogMiddleware {
                inner: service,
                enabled: true,
            };

            let mut request = create_request(method, uri, body);

            // 添加 content-length 头
            if let Some(body) = request.body().size_hint().upper() {
                request
                    .headers_mut()
                    .insert("content-length", body.to_string().parse().unwrap());
            }

            let response = middleware.call(request).await.unwrap();
            assert_eq!(response.status(), expected_status);
        }
    }

    #[tokio::test]
    async fn test_disabled_middleware() {
        println!("\n=== Testing Disabled Middleware ===");

        let service = tower::service_fn(|_req: Request<Body>| async move {
            Ok::<_, Infallible>(Response::new(Body::from("ok")))
        });

        let mut middleware = OperationLogMiddleware {
            inner: service,
            enabled: false,
        };

        let request = create_request(Method::POST, "/test", Some(json!({"test": true})));
        let response = middleware.call(request).await.unwrap();

        assert_eq!(response.status(), StatusCode::OK);
        assert!(
            response.extensions().get::<OperationLogContext>().is_none(),
            "中间件关闭时不应产生审计上下文"
        );
    }
}
