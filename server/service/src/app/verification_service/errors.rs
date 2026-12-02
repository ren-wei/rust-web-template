use server_core::web::error::{ApiError, AppError};
use thiserror::Error;

use crate::notification::NotificationError;

/// APP 验证码服务错误
#[derive(Error, Debug)]
pub enum AppVerificationError {
    #[error("验证码服务未配置")]
    VerificationNotConfig,

    #[error("发送频率限制: {0}")]
    RateLimited(String),

    #[error("存储错误: {0}")]
    StorageError(String),

    #[error("通知服务错误: {0}")]
    NotificationError(String),

    #[error("配置错误: {0}")]
    ConfigError(String),

    #[error("验证码错误")]
    InvalidVerificationCode,

    #[error("请先发送验证码")]
    VerificationCodeNotSent,

    #[error("未知错误: {0}")]
    Unknown(String),
}

impl ApiError for AppVerificationError {
    fn code(&self) -> u16 {
        match self {
            AppVerificationError::VerificationNotConfig => 2101,
            AppVerificationError::RateLimited(_) => 2102,
            AppVerificationError::StorageError(_) => 2103,
            AppVerificationError::NotificationError(_) => 2104,
            AppVerificationError::ConfigError(_) => 2105,
            AppVerificationError::InvalidVerificationCode => 2106,
            AppVerificationError::VerificationCodeNotSent => 2107,
            AppVerificationError::Unknown(_) => 2199,
        }
    }

    fn message(&self) -> String {
        format!("{}", self)
    }
}

impl From<AppVerificationError> for AppError {
    fn from(err: AppVerificationError) -> Self {
        AppError::new(err.code(), err.message())
    }
}

impl From<redis::RedisError> for AppVerificationError {
    fn from(e: redis::RedisError) -> Self {
        AppVerificationError::StorageError(format!("Redis错误: {}", e))
    }
}

impl From<NotificationError> for AppVerificationError {
    fn from(e: NotificationError) -> Self {
        AppVerificationError::NotificationError(e.to_string())
    }
}
