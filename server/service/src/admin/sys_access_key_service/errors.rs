//! AccessKey 服务错误定义

use server_core::web::error::{ApiError, AppError};
use thiserror::Error;

use crate::admin::helper::user_directory::UserDirectoryError;

/// AccessKey 服务错误
#[derive(Error, Debug)]
pub enum AccessKeyError {
    /// AccessKey 不存在
    #[error("AccessKey 不存在")]
    AccessKeyNotFound,

    /// 数据库错误
    #[error("数据库错误: {0}")]
    DatabaseError(String),
}

impl ApiError for AccessKeyError {
    fn code(&self) -> u16 {
        match self {
            AccessKeyError::AccessKeyNotFound => 1401,
            AccessKeyError::DatabaseError(_) => 1498,
        }
    }

    fn message(&self) -> String {
        format!("{}", self)
    }
}

impl From<AccessKeyError> for AppError {
    fn from(err: AccessKeyError) -> Self {
        AppError::new(err.code(), err.message())
    }
}

impl From<sea_orm::DbErr> for AccessKeyError {
    fn from(err: sea_orm::DbErr) -> Self {
        AccessKeyError::DatabaseError(err.to_string())
    }
}

impl From<UserDirectoryError> for AccessKeyError {
    fn from(err: UserDirectoryError) -> Self {
        match err {
            UserDirectoryError::DatabaseError(message) => AccessKeyError::DatabaseError(message),
        }
    }
}
