//! 系统概览服务错误。

use server_core::web::error::{ApiError, AppError};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum DashboardError {
    #[error("数据库错误: {0}")]
    DatabaseError(String),
    #[error("缓存错误: {0}")]
    CacheError(String),
}

impl ApiError for DashboardError {
    fn code(&self) -> u16 {
        2197
    }

    fn message(&self) -> String {
        self.to_string()
    }
}

impl From<DashboardError> for AppError {
    fn from(error: DashboardError) -> Self {
        AppError::new(error.code(), error.message())
    }
}

impl From<sea_orm::DbErr> for DashboardError {
    fn from(error: sea_orm::DbErr) -> Self {
        Self::DatabaseError(error.to_string())
    }
}

impl From<redis::RedisError> for DashboardError {
    fn from(error: redis::RedisError) -> Self {
        Self::CacheError(error.to_string())
    }
}
