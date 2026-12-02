//! 系统认证服务错误定义

use server_core::web::error::{ApiError, AppError};
use thiserror::Error;

/// 系统认证服务错误
#[derive(Error, Debug)]
pub enum AuthError {
    /// 用户不存在
    #[error("用户不存在")]
    UserNotFound,

    /// 密码错误
    #[error("密码错误")]
    WrongPassword,

    /// 认证失败
    #[error("认证失败")]
    AuthenticationFailed,

    /// 账号状态不允许登录（已停用/禁用）
    #[error("账号已被停用或禁用")]
    UserDisabled,

    /// 同一 IP 对该账号的失败次数过多，暂时锁定
    #[error("您密码错误次数过多，账号已锁定，请{}分钟后重试", .retry_after_seconds.div_ceil(60))]
    TooManyAttempts { retry_after_seconds: u64 },

    /// 刷新令牌不存在、已过期或已被使用
    #[error("刷新令牌无效")]
    InvalidRefreshToken,

    /// 令牌生成失败
    #[error("令牌生成失败: {0}")]
    TokenGeneration(String),

    /// 数据库错误
    #[error("数据库错误: {0}")]
    DatabaseError(String),
}

impl ApiError for AuthError {
    fn code(&self) -> u16 {
        match self {
            AuthError::UserNotFound => 1501,
            AuthError::WrongPassword => 1502,
            AuthError::AuthenticationFailed => 1503,
            AuthError::UserDisabled => 1510,
            AuthError::InvalidRefreshToken => 1511,
            AuthError::TooManyAttempts { .. } => 1514,
            AuthError::TokenGeneration(_) => 1597,
            AuthError::DatabaseError(_) => 1598,
        }
    }

    fn message(&self) -> String {
        format!("{}", self)
    }
}

impl From<AuthError> for AppError {
    fn from(err: AuthError) -> Self {
        AppError::new(err.code(), err.message())
    }
}

impl From<sea_orm::DbErr> for AuthError {
    fn from(err: sea_orm::DbErr) -> Self {
        AuthError::DatabaseError(err.to_string())
    }
}

/// 认证事件错误
#[derive(Error, Debug)]
pub enum EventError {
    #[error("Failed to send event: {0}")]
    SendError(#[from] tokio::sync::mpsc::error::SendError<Box<dyn std::any::Any + Send>>),

    #[error("Failed to handle login event: {0}")]
    LoginHandlerError(String),
}
