//! 认证 API 接口
//! 处理用户注册、登录、Token 刷新、密码修改等功能

use std::sync::Arc;

use axum::{Extension, extract::ConnectInfo, http::HeaderMap};
use axum_extra::{TypedHeader, headers::UserAgent};
use serde::Deserialize;
use server_core::web::{auth::User, error::AppError, res::Res, validator::ValidatedForm};
use server_service::app::auth_service::input::{VerificationPurpose, VerificationType};
use server_service::app::{AppAuthService, TAppAuthService};
use utoipa::ToSchema;
use validator::Validate;

#[utoipa::path(
    post,
    path = "/app/v1/auth/register",
    request_body = AppRegisterRequest,
    responses(
        (status = 200, description = "用户注册成功，直接返回登录令牌", body = RegisterResponse)
    ),
    summary = "用户注册",
    description = "注册新用户；注册即登录，返回的令牌可直接当登录态使用。",
    tag = "app/auth"
)]
/// 用户注册
pub async fn register(
    Extension(service): Extension<Arc<AppAuthService>>,
    ValidatedForm(input): ValidatedForm<AppRegisterRequest>,
) -> Result<Res<RegisterResponse>, AppError> {
    let result = service.register(input.into()).await?;
    Ok(Res::new_data(result.into()))
}

#[utoipa::path(
    post,
    path = "/app/v1/auth/login",
    request_body = AppLoginRequest,
    responses(
        (status = 200, description = "用户登录成功", body = AppAuthResponse)
    ),
    summary = "用户登录",
    description = "用户登录并返回访问令牌。",
    tag = "app/auth"
)]
/// 用户登录
pub async fn login(
    ConnectInfo(_addr): ConnectInfo<std::net::SocketAddr>,
    _headers: HeaderMap,
    TypedHeader(_user_agent): TypedHeader<UserAgent>,
    Extension(service): Extension<Arc<AppAuthService>>,
    ValidatedForm(input): ValidatedForm<AppLoginRequest>,
) -> Result<Res<AppAuthResponse>, AppError> {
    let result = service.login(input.into()).await?;
    Ok(Res::new_data(result.into()))
}

#[utoipa::path(
    post,
    path = "/app/v1/auth/refresh",
    request_body = RefreshTokenRequest,
    responses(
        (status = 200, description = "刷新 Token成功", body = RefreshTokenResponse)
    ),
    summary = "刷新 Token",
    description = "使用刷新令牌获取新的访问令牌。",
    tag = "app/auth"
)]
/// 刷新 Token
pub async fn refresh_token(
    Extension(service): Extension<Arc<AppAuthService>>,
    ValidatedForm(input): ValidatedForm<RefreshTokenRequest>,
) -> Result<Res<RefreshTokenResponse>, AppError> {
    let result = service.refresh_token(input.into()).await?;
    Ok(Res::new_data(result.into()))
}

#[utoipa::path(
    post,
    path = "/app/v1/auth/logout",
    responses(
        (status = 200, description = "退出登录成功")
    ),
    summary = "退出登录",
    description = "注销当前访问令牌。",
    tag = "app/auth"
)]
/// 退出登录
pub async fn logout(
    Extension(user): Extension<User>,
    headers: HeaderMap,
    Extension(service): Extension<Arc<AppAuthService>>,
) -> Result<Res<()>, AppError> {
    // 从 Authorization header 中提取 token
    let token = headers
        .get("Authorization")
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.strip_prefix("Bearer "))
        .map(|s| s.to_string())
        .unwrap_or_default();

    let user_id = user.user_id().parse::<i32>()?;

    service.logout(user_id, &token).await?;
    Ok(Res::new_data(()))
}

#[utoipa::path(
    post,
    path = "/app/v1/auth/reset-password",
    request_body = ResetPasswordRequest,
    responses(
        (status = 200, description = "重置密码成功")
    ),
    summary = "重置密码",
    description = "通过验证码重置用户密码。",
    tag = "app/auth"
)]
/// 重置密码
pub async fn reset_password(
    Extension(service): Extension<Arc<AppAuthService>>,
    ValidatedForm(input): ValidatedForm<ResetPasswordRequest>,
) -> Result<Res<()>, AppError> {
    service.reset_password(input.into()).await?;
    Ok(Res::new_data(()))
}

#[utoipa::path(
    post,
    path = "/app/v1/auth/change-password",
    request_body = ChangePasswordRequest,
    responses(
        (status = 200, description = "修改密码成功")
    ),
    summary = "修改密码",
    description = "已登录用户修改自己的密码。",
    tag = "app/auth"
)]
/// 修改密码（已登录用户）
pub async fn change_password(
    Extension(user): Extension<User>,
    Extension(service): Extension<Arc<AppAuthService>>,
    ValidatedForm(input): ValidatedForm<ChangePasswordRequest>,
) -> Result<Res<()>, AppError> {
    let user_id = user.user_id().parse::<i32>()?;
    service.change_password(user_id, input.into()).await?;
    Ok(Res::new_data(()))
}

#[utoipa::path(
    get,
    path = "/app/v1/auth/user-info",
    responses(
        (status = 200, description = "获取用户信息成功", body = AppUserInfoResponse)
    ),
    summary = "获取用户信息",
    description = "获取当前登录用户的详细信息。",
    tag = "app/auth"
)]
/// 获取当前用户信息
pub async fn get_user_info(
    Extension(user): Extension<User>,
    Extension(service): Extension<Arc<AppAuthService>>,
) -> Result<Res<AppUserInfoResponse>, AppError> {
    let user_id = user.user_id().parse::<i32>()?;
    let result = service.get_user_info(user_id).await?;
    Ok(Res::new_data(result.into()))
}

#[utoipa::path(
    put,
    path = "/app/v1/auth/profile",
    request_body = UpdateProfileRequest,
    responses(
        (status = 200, description = "更新个人资料成功", body = AppUserInfoResponse)
    ),
    summary = "更新个人资料",
    description = "更新当前用户的用户名显示名。用户名可重复，仅用于展示。",
    tag = "app/auth"
)]
/// 更新个人资料（用户名显示名）
pub async fn update_profile(
    Extension(user): Extension<User>,
    Extension(service): Extension<Arc<AppAuthService>>,
    ValidatedForm(input): ValidatedForm<UpdateProfileRequest>,
) -> Result<Res<AppUserInfoResponse>, AppError> {
    let user_id = user.user_id().parse::<i32>()?;
    let result = service.update_profile(user_id, input.into()).await?;
    Ok(Res::new_data(result.into()))
}

#[utoipa::path(
    post,
    path = "/app/v1/auth/send-verification-code",
    request_body = SendVerificationCodeRequest,
    responses(
        (status = 200, description = "发送验证码成功")
    ),
    summary = "发送验证码",
    description = "向邮箱或手机号发送验证码。",
    tag = "app/auth"
)]
/// 发送验证码
pub async fn send_verification_code(
    Extension(service): Extension<Arc<AppAuthService>>,
    ValidatedForm(input): ValidatedForm<SendVerificationCodeRequest>,
) -> Result<Res<()>, AppError> {
    service
        .send_verification_code(
            &input.target,
            input.verification_type.into(),
            input.purpose.into(),
        )
        .await?;

    Ok(Res::new_message("验证码发送成功"))
}

// ==================== Request 定义 ====================

/// 用户注册请求
#[derive(Debug, Deserialize, Validate, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct AppRegisterRequest {
    /// 用户名显示名（可选，1-50 个字符；不传则按邮箱/手机号生成默认值）
    #[validate(length(min = 1, max = 50, message = "用户名必须在 1-50 个字符之间"))]
    #[serde(default)]
    pub username: Option<String>,
    /// 密码（6-100 个字符）
    #[validate(length(min = 6, max = 100, message = "密码必须在 6-100 个字符之间"))]
    pub password: String,
    /// 邮箱地址（可选）
    #[validate(email(message = "请输入正确的邮箱格式"))]
    pub email: Option<String>,
    /// 手机号（可选）
    #[validate(length(min = 11, max = 11, message = "请输入正确的手机号格式"))]
    pub phone_number: Option<String>,
    /// 验证码（4-10 个字符）
    #[validate(length(min = 4, max = 10, message = "验证码格式不正确"))]
    pub verification_code: String,
}

/// 用户登录请求
#[derive(Debug, Deserialize, Validate, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct AppLoginRequest {
    /// 邮箱或手机号
    #[validate(length(min = 1, max = 255, message = "邮箱或手机号必须在 1-255 个字符之间"))]
    pub identifier: String,
    /// 密码（6-100 个字符）
    #[validate(length(min = 6, max = 100, message = "密码必须在 6-100 个字符之间"))]
    pub password: String,
    /// 验证码（4-10 个字符）
    #[validate(length(min = 4, max = 10, message = "验证码格式不正确"))]
    pub verification_code: String,
}

/// 刷新 Token 请求
#[derive(Debug, Deserialize, Validate, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct RefreshTokenRequest {
    /// 刷新令牌
    #[validate(length(min = 1, message = "刷新令牌不能为空"))]
    pub refresh_token: String,
}

/// 重置密码请求
#[derive(Debug, Deserialize, Validate, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ResetPasswordRequest {
    /// 邮箱或手机号
    #[validate(length(min = 1, max = 255, message = "邮箱或手机号必须在 1-255 个字符之间"))]
    pub identifier: String,
    /// 新密码（6-100 个字符）
    #[validate(length(min = 6, max = 100, message = "新密码必须在 6-100 个字符之间"))]
    pub new_password: String,
    /// 验证码
    #[validate(length(min = 1, message = "验证码不能为空"))]
    pub verification_code: String,
    /// 验证类型
    pub verification_type: ApiVerificationType,
}

/// 修改密码请求（已登录用户）
#[derive(Debug, Deserialize, Validate, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ChangePasswordRequest {
    /// 旧密码（6-100 个字符）
    #[validate(length(min = 6, max = 100, message = "旧密码必须在 6-100 个字符之间"))]
    pub old_password: String,
    /// 新密码（6-100 个字符）
    #[validate(length(min = 6, max = 100, message = "新密码必须在 6-100 个字符之间"))]
    pub new_password: String,
}

/// 更新个人资料请求
#[derive(Debug, Deserialize, Validate, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct UpdateProfileRequest {
    /// 用户名显示名（1-50 个字符，允许重复）
    #[validate(length(min = 1, max = 50, message = "用户名必须在 1-50 个字符之间"))]
    pub username: String,
}

/// 发送验证码请求
#[derive(Debug, Deserialize, Validate, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct SendVerificationCodeRequest {
    /// 接收地址（邮箱或手机号）
    #[validate(length(min = 1, message = "接收地址不能为空"))]
    pub target: String,
    /// 类型
    pub verification_type: ApiVerificationType,
    /// 用途
    pub purpose: ApiVerificationPurpose,
}

// ==================== Response 定义 ====================

/// 用户注册响应
#[derive(Debug, serde::Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct RegisterResponse {
    /// 用户ID
    pub user_id: i32,
    /// 用户名
    pub username: String,
    /// 注册时间（时间戳，毫秒）
    pub created_at: u64,
    /// 访问令牌（注册即登录）
    pub token: String,
    /// 刷新令牌
    pub refresh_token: String,
    /// 令牌过期时间（秒）
    pub expires_in: i64,
    /// 令牌类型
    pub token_type: String,
}

/// APP 认证响应
#[derive(Debug, serde::Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct AppAuthResponse {
    /// 访问令牌
    pub token: String,
    /// 刷新令牌
    pub refresh_token: String,
    /// 令牌过期时间（秒）
    pub expires_in: i64,
    /// 令牌类型
    pub token_type: String,
}

/// Token 刷新响应
#[derive(Debug, serde::Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct RefreshTokenResponse {
    /// 新的访问令牌
    pub token: String,
    /// 新的刷新令牌
    pub refresh_token: String,
    /// 令牌过期时间（秒）
    pub expires_in: i64,
    /// 令牌类型
    pub token_type: String,
}

/// APP 用户信息响应
#[derive(Debug, serde::Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct AppUserInfoResponse {
    /// 用户ID
    pub user_id: i32,
    /// 用户名
    pub username: String,
    /// 头像
    pub avatar: String,
    /// 邮箱
    pub email: String,
    /// 手机号
    pub phone_number: String,
    /// 状态
    pub status: String,
    /// 最后登录时间（时间戳，毫秒）
    pub last_login_at: u64,
}

// ==================== API 层枚举定义 ====================

/// 验证码类型
#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum ApiVerificationType {
    Email,
    Sms,
}

/// 验证码用途
#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum ApiVerificationPurpose {
    Register,
    ResetPassword,
    BindEmail,
    BindPhone,
    Login,
}

// ==================== From trait 实现 ====================

impl From<AppRegisterRequest> for server_service::app::auth_service::input::AppRegisterInput {
    fn from(req: AppRegisterRequest) -> Self {
        Self {
            username: req.username,
            password: req.password,
            email: req.email,
            phone_number: req.phone_number,
            verification_code: req.verification_code,
        }
    }
}

impl From<UpdateProfileRequest> for server_service::app::auth_service::input::UpdateProfileInput {
    fn from(req: UpdateProfileRequest) -> Self {
        Self {
            username: req.username,
        }
    }
}

impl From<AppLoginRequest> for server_service::app::auth_service::input::AppLoginInput {
    fn from(req: AppLoginRequest) -> Self {
        Self {
            identifier: req.identifier,
            password: req.password,
            verification_code: req.verification_code,
        }
    }
}

impl From<RefreshTokenRequest> for server_service::app::auth_service::input::RefreshTokenInput {
    fn from(req: RefreshTokenRequest) -> Self {
        Self {
            refresh_token: req.refresh_token,
        }
    }
}

impl From<ApiVerificationType> for VerificationType {
    fn from(t: ApiVerificationType) -> Self {
        match t {
            ApiVerificationType::Email => Self::Email,
            ApiVerificationType::Sms => Self::Sms,
        }
    }
}

impl From<ApiVerificationPurpose> for VerificationPurpose {
    fn from(p: ApiVerificationPurpose) -> Self {
        match p {
            ApiVerificationPurpose::Register => Self::Register,
            ApiVerificationPurpose::ResetPassword => Self::ResetPassword,
            ApiVerificationPurpose::BindEmail => Self::BindEmail,
            ApiVerificationPurpose::BindPhone => Self::BindPhone,
            ApiVerificationPurpose::Login => Self::Login,
        }
    }
}

impl From<ResetPasswordRequest> for server_service::app::auth_service::input::ResetPasswordInput {
    fn from(req: ResetPasswordRequest) -> Self {
        Self {
            identifier: req.identifier,
            new_password: req.new_password,
            verification_code: req.verification_code,
            verification_type: req.verification_type.into(),
        }
    }
}

impl From<ChangePasswordRequest> for server_service::app::auth_service::input::ChangePasswordInput {
    fn from(req: ChangePasswordRequest) -> Self {
        Self {
            old_password: req.old_password,
            new_password: req.new_password,
        }
    }
}

impl From<SendVerificationCodeRequest>
    for server_service::app::auth_service::input::SendVerificationCodeInput
{
    fn from(req: SendVerificationCodeRequest) -> Self {
        Self {
            target: req.target,
            verification_type: req.verification_type.into(),
            purpose: req.purpose.into(),
        }
    }
}

impl From<server_service::app::auth_service::output::RegisterOutput> for RegisterResponse {
    fn from(output: server_service::app::auth_service::output::RegisterOutput) -> Self {
        Self {
            user_id: output.user_id,
            username: output.username,
            created_at: output.created_at,
            token: output.token,
            refresh_token: output.refresh_token,
            expires_in: output.expires_in,
            token_type: format!("{:?}", output.token_type),
        }
    }
}

impl From<server_service::app::auth_service::output::AppAuthOutput> for AppAuthResponse {
    fn from(output: server_service::app::auth_service::output::AppAuthOutput) -> Self {
        Self {
            token: output.token,
            refresh_token: output.refresh_token,
            expires_in: output.expires_in,
            token_type: format!("{:?}", output.token_type),
        }
    }
}

impl From<server_service::app::auth_service::output::RefreshTokenOutput> for RefreshTokenResponse {
    fn from(output: server_service::app::auth_service::output::RefreshTokenOutput) -> Self {
        Self {
            token: output.token,
            refresh_token: output.refresh_token,
            expires_in: output.expires_in,
            token_type: format!("{:?}", output.token_type),
        }
    }
}

impl From<server_service::app::auth_service::output::AppUserInfoOutput> for AppUserInfoResponse {
    fn from(output: server_service::app::auth_service::output::AppUserInfoOutput) -> Self {
        Self {
            user_id: output.user_id,
            username: output.username,
            avatar: output.avatar,
            email: output.email,
            phone_number: output.phone_number,
            status: output.status,
            last_login_at: output.last_login_at,
        }
    }
}

pub mod openapi {
    use utoipa::OpenApi;

    use super::{
        ApiVerificationPurpose, ApiVerificationType, AppAuthResponse, AppLoginRequest,
        AppRegisterRequest, AppUserInfoResponse, ChangePasswordRequest, RefreshTokenRequest,
        RefreshTokenResponse, RegisterResponse, ResetPasswordRequest, SendVerificationCodeRequest,
        UpdateProfileRequest,
    };

    #[derive(OpenApi)]
    #[openapi(
        paths(
            super::register,
            super::login,
            super::refresh_token,
            super::logout,
            super::reset_password,
            super::change_password,
            super::get_user_info,
            super::update_profile,
            super::send_verification_code,
        ),
        components(
            schemas(
                AppRegisterRequest,
                AppLoginRequest,
                RefreshTokenRequest,
                ResetPasswordRequest,
                ChangePasswordRequest,
                UpdateProfileRequest,
                SendVerificationCodeRequest,
                RegisterResponse,
                AppAuthResponse,
                RefreshTokenResponse,
                AppUserInfoResponse,
                ApiVerificationType,
                ApiVerificationPurpose,
            )
        ),
        tags(
            (name = "app/auth", description = "App 认证接口")
        )
    )]
    pub struct AuthOpenApi;

    #[allow(dead_code)]
    pub fn openapi() -> utoipa::openapi::OpenApi {
        AuthOpenApi::openapi()
    }
}
