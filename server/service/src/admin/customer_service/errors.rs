//! 用户（前台注册用户）运营服务错误定义

use server_core::web::error::{ApiError, AppError};
use thiserror::Error;

/// 用户运营服务错误
#[derive(Error, Debug)]
pub enum CustomerError {
    /// 用户不存在
    #[error("用户不存在: id={0}")]
    UserNotFound(i32),

    /// 状态非法（仅支持启用/禁用）
    #[error("仅支持启用或禁用操作")]
    InvalidStatus,

    /// 数据库错误
    #[error("数据库错误: {0}")]
    DatabaseError(String),

    /// 缓存错误（在线心跳读取失败）
    #[error("缓存错误: {0}")]
    CacheError(String),
}

impl ApiError for CustomerError {
    fn code(&self) -> u16 {
        match self {
            CustomerError::UserNotFound(_) => 1601,
            CustomerError::InvalidStatus => 1604,
            CustomerError::CacheError(_) => 1605,
            CustomerError::DatabaseError(_) => 1698,
        }
    }

    fn message(&self) -> String {
        format!("{}", self)
    }
}

impl From<CustomerError> for AppError {
    fn from(err: CustomerError) -> Self {
        AppError::new(err.code(), err.message())
    }
}

impl From<sea_orm::DbErr> for CustomerError {
    fn from(err: sea_orm::DbErr) -> Self {
        CustomerError::DatabaseError(err.to_string())
    }
}

impl From<redis::RedisError> for CustomerError {
    fn from(err: redis::RedisError) -> Self {
        CustomerError::CacheError(err.to_string())
    }
}
