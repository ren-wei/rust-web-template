use server_core::web::error::{ApiError, AppError};
use thiserror::Error;

use crate::app::AppVerificationError;

/// APP 认证服务错误
#[derive(Error, Debug)]
pub enum AppAuthError {
    #[error("用户不存在")]
    UserNotFound,

    #[error("密码错误")]
    WrongPassword,

    #[error("用户已被禁用")]
    UserDisabled,

    #[error("用户已存在")]
    UserAlreadyExists,

    #[error("Token生成错误")]
    TokenGenerationError,

    #[error("刷新令牌无效")]
    InvalidRefreshToken,

    #[error("新旧密码不能相同")]
    SamePassword,

    #[error("未绑定邮箱")]
    EmailUnbound,

    #[error("未绑定手机号")]
    PhoneUnbound,

    #[error("邮箱或手机号未提供")]
    EmailOrPhoneNotProvided,

    #[error("密码加密失败")]
    PasswordHashError,

    #[error("配置错误")]
    ConfigError,

    #[error("数据库错误")]
    DatabaseError(
        #[source]
        #[from]
        sea_orm::DbErr,
    ),

    #[error("Redis错误")]
    RedisError,

    #[error("通知服务错误: {0}")]
    NotificationError(String),

    #[error("请输入邮箱或手机号")]
    InvalidLoginIdentifier,

    #[error("用户名必须在 1-50 个字符之间")]
    InvalidUsername,

    #[error("该邮箱后缀不允许注册")]
    EmailSuffixNotAllowed,

    #[error("{0}")]
    Other(AppError),
}

impl ApiError for AppAuthError {
    fn code(&self) -> u16 {
        match self {
            AppAuthError::UserNotFound => 2001,
            AppAuthError::WrongPassword => 2002,
            AppAuthError::UserDisabled => 2003,
            AppAuthError::UserAlreadyExists => 2004,
            AppAuthError::TokenGenerationError => 2005,
            AppAuthError::InvalidRefreshToken => 2006,
            AppAuthError::SamePassword => 2007,
            AppAuthError::EmailUnbound => 2008,
            AppAuthError::PhoneUnbound => 2009,
            AppAuthError::EmailOrPhoneNotProvided => 2010,
            AppAuthError::PasswordHashError => 2011,
            AppAuthError::ConfigError => 2012,
            AppAuthError::DatabaseError(_) => 2013,
            AppAuthError::RedisError => 2014,
            AppAuthError::NotificationError(_) => 2015,
            AppAuthError::InvalidLoginIdentifier => 2016,
            AppAuthError::InvalidUsername => 2017,
            AppAuthError::EmailSuffixNotAllowed => 2019,
            AppAuthError::Other(other) => other.code(),
        }
    }

    fn message(&self) -> String {
        format!("{}", self)
    }
}

impl From<AppAuthError> for AppError {
    fn from(err: AppAuthError) -> Self {
        AppError::new(err.code(), err.message())
    }
}

impl From<redis::RedisError> for AppAuthError {
    fn from(_err: redis::RedisError) -> Self {
        AppAuthError::RedisError
    }
}

impl From<std::num::ParseIntError> for AppAuthError {
    fn from(_err: std::num::ParseIntError) -> Self {
        AppAuthError::UserNotFound
    }
}

impl From<server_core::web::jwt::JwtError> for AppAuthError {
    fn from(_err: server_core::web::jwt::JwtError) -> Self {
        AppAuthError::TokenGenerationError
    }
}

impl From<AppVerificationError> for AppAuthError {
    fn from(err: AppVerificationError) -> Self {
        Self::Other(err.into())
    }
}

impl From<Box<dyn std::error::Error + Send + Sync>> for AppAuthError {
    fn from(_err: Box<dyn std::error::Error + Send + Sync>) -> Self {
        AppAuthError::TokenGenerationError
    }
}
