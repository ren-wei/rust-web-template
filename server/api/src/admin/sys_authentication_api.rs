use std::{net::SocketAddr, sync::Arc};

use axum::{Extension, extract::ConnectInfo, http::HeaderMap};
use axum_casbin::CasbinAxumLayer;
use axum_extra::{TypedHeader, headers::UserAgent};
use serde::{Deserialize, Serialize};
use server_core::web::{
    RequestId, auth::User, error::AppError, res::Res, util::ClientIp, validator::ValidatedForm,
};
use server_service::{
    Audience,
    admin::{
        LoginContext, LoginInput, RefreshTokenInput, SysAuthService, SysAuthorizationService,
        TAuthService, TAuthorizationService,
    },
};
use validator::Validate;

use super::sys_menu_api::MenuRouteResponse;

// ==================== 请求定义 ====================

/// 账号密码登录
#[derive(Debug, Deserialize, Validate)]
pub struct LoginRequest {
    /// 用户名 / 邮箱 / 手机号
    #[validate(length(
        min = 1,
        max = 50,
        message = "用户名不能为空，且长度不能超过 50 个字符"
    ))]
    pub identifier: String,
    /// 密码
    #[validate(length(
        min = 6,
        max = 100,
        message = "密码不能为空，且长度需在 6~100 个字符之间"
    ))]
    pub password: String,
}

impl From<LoginRequest> for LoginInput {
    fn from(request: LoginRequest) -> Self {
        Self {
            identifier: request.identifier,
            password: request.password,
        }
    }
}

/// 刷新访问令牌
#[derive(Debug, Deserialize, Validate)]
#[serde(rename_all = "camelCase")]
pub struct RefreshTokenRequest {
    /// 登录时下发的刷新令牌
    #[validate(length(min = 1, message = "刷新令牌不能为空"))]
    pub refresh_token: String,
}

impl From<RefreshTokenRequest> for RefreshTokenInput {
    fn from(request: RefreshTokenRequest) -> Self {
        Self {
            refresh_token: request.refresh_token,
        }
    }
}

/// 为角色分配权限
#[derive(Debug, Deserialize, Validate)]
#[serde(rename_all = "camelCase")]
pub struct AssignPermissionRequest {
    /// 域编码
    #[validate(length(min = 1, message = "域编码不能为空"))]
    pub domain: String,
    /// 角色 ID
    #[validate(length(min = 1, message = "角色 ID 不能为空"))]
    pub role_id: String,
    /// 权限列表
    #[validate(length(min = 1, message = "权限列表不能为空"))]
    pub permissions: Vec<String>,
}

/// 为角色分配路由
#[derive(Debug, Deserialize, Validate)]
#[serde(rename_all = "camelCase")]
pub struct AssignRouteRequest {
    /// 域编码
    #[validate(length(min = 1, message = "域编码不能为空"))]
    pub domain: String,
    /// 角色 ID
    #[validate(length(min = 1, message = "角色 ID 不能为空"))]
    pub role_id: String,
    /// 路由列表
    #[validate(length(min = 1, message = "路由列表不能为空"))]
    pub route_ids: Vec<i32>,
}

// ==================== 响应定义 ====================

/// 登录响应
#[derive(Debug, Serialize)]
pub struct AuthResponse {
    /// 访问令牌
    pub token: String,
    /// 刷新令牌
    pub refresh_token: String,
}

impl From<server_service::admin::AuthOutput> for AuthResponse {
    fn from(output: server_service::admin::AuthOutput) -> Self {
        Self {
            token: output.token,
            refresh_token: output.refresh_token,
        }
    }
}

/// 当前登录用户响应
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UserInfoResponse {
    /// 用户ID
    pub user_id: String,
    /// 用户名
    pub user_name: String,
    /// 角色列表
    pub roles: Vec<String>,
}

/// 用户路由响应
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UserRouteResponse {
    /// 路由列表
    pub routes: Vec<MenuRouteResponse>,
    /// 首页路由
    pub home: String,
}

impl From<server_service::admin::UserRoute> for UserRouteResponse {
    fn from(route: server_service::admin::UserRoute) -> Self {
        Self {
            routes: route.routes.into_iter().map(Into::into).collect(),
            home: route.home,
        }
    }
}

// ==================== 接口 ====================

pub struct SysAuthenticationApi;

impl SysAuthenticationApi {
    pub async fn login_handler(
        ConnectInfo(addr): ConnectInfo<SocketAddr>,
        headers: HeaderMap,
        TypedHeader(user_agent): TypedHeader<UserAgent>,
        Extension(request_id): Extension<RequestId>,
        Extension(service): Extension<Arc<SysAuthService>>,
        ValidatedForm(input): ValidatedForm<LoginRequest>,
    ) -> Result<Res<AuthResponse>, AppError> {
        let client_ip = {
            let header_ip = ClientIp::get_real_ip(&headers);
            if header_ip == "unknown" {
                addr.ip().to_string()
            } else {
                header_ip
            }
        };

        let address = xdb::searcher::search_by_ip(client_ip.as_str())
            .unwrap_or_else(|_| "Unknown Location".to_string());

        let login_context = LoginContext {
            client_ip,
            client_port: Some(addr.port() as i32),
            address,
            user_agent: user_agent.as_str().to_string(),
            request_id: request_id.to_string(),
            audience: Audience::ManagementPlatform,
            login_type: "PC".to_string(),
            domain: "built-in".to_string(),
        };

        let auth = service.pwd_login(input.into(), login_context).await?;

        Ok(Res::new_data(auth.into()))
    }

    /// 使用刷新令牌获取新的访问令牌；刷新令牌一次性使用，成功后自动轮换
    pub async fn refresh_token_handler(
        ConnectInfo(addr): ConnectInfo<SocketAddr>,
        headers: HeaderMap,
        TypedHeader(user_agent): TypedHeader<UserAgent>,
        Extension(request_id): Extension<RequestId>,
        Extension(service): Extension<Arc<SysAuthService>>,
        ValidatedForm(input): ValidatedForm<RefreshTokenRequest>,
    ) -> Result<Res<AuthResponse>, AppError> {
        let client_ip = {
            let header_ip = ClientIp::get_real_ip(&headers);
            if header_ip == "unknown" {
                addr.ip().to_string()
            } else {
                header_ip
            }
        };

        let address = xdb::searcher::search_by_ip(client_ip.as_str())
            .unwrap_or_else(|_| "Unknown Location".to_string());

        let login_context = LoginContext {
            client_ip,
            client_port: Some(addr.port() as i32),
            address,
            user_agent: user_agent.as_str().to_string(),
            request_id: request_id.to_string(),
            audience: Audience::ManagementPlatform,
            login_type: "PC".to_string(),
            domain: "built-in".to_string(),
        };

        let auth = service.refresh_token(input.into(), login_context).await?;

        Ok(Res::new_data(auth.into()))
    }

    pub async fn get_user_info(
        Extension(user): Extension<User>,
    ) -> Result<Res<UserInfoResponse>, AppError> {
        let user_info = UserInfoResponse {
            user_id: user.user_id(),
            user_name: user.username(),
            roles: user.subject(),
        };

        Ok(Res::new_data(user_info))
    }

    pub async fn get_user_routes(
        Extension(user): Extension<User>,
        Extension(service): Extension<Arc<SysAuthService>>,
    ) -> Result<Res<UserRouteResponse>, AppError> {
        let routes = service
            .get_user_routes(&user.subject(), &user.domain())
            .await?;

        Ok(Res::new_data(routes.into()))
    }

    /// 为角色分配权限
    ///
    /// 将指定的权限分配给指定域中的角色。
    pub async fn assign_permission(
        Extension(service): Extension<Arc<SysAuthorizationService>>,
        Extension(mut cache_enforcer): Extension<CasbinAxumLayer>,
        ValidatedForm(input): ValidatedForm<AssignPermissionRequest>,
    ) -> Result<Res<()>, AppError> {
        let enforcer = cache_enforcer.get_enforcer();

        service
            .assign_permission(input.domain, input.role_id, input.permissions, enforcer)
            .await?;

        Ok(Res::new_data(()))
    }

    /// 为角色分配路由
    ///
    /// 将指定的路由分配给指定域中的角色。
    pub async fn assign_routes(
        Extension(service): Extension<Arc<SysAuthorizationService>>,
        ValidatedForm(input): ValidatedForm<AssignRouteRequest>,
    ) -> Result<Res<()>, AppError> {
        service
            .assign_routes(input.domain, input.role_id, input.route_ids)
            .await?;

        Ok(Res::new_data(()))
    }
}
