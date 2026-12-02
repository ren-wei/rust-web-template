//! 系统域服务错误定义

use server_core::web::error::{ApiError, AppError};
use thiserror::Error;

use crate::admin::helper::user_directory::UserDirectoryError;

/// 系统域服务错误
#[derive(Error, Debug)]
pub enum DomainError {
    /// 域不存在
    #[error("域不存在")]
    DomainNotFound,

    /// 系统已收敛为单域，不允许创建、修改或删除域
    #[error("系统仅支持内置域，不允许创建、修改或删除域")]
    SingleDomainOnly,

    /// 数据库错误
    #[error("数据库错误: {0}")]
    DatabaseError(String),
}

impl ApiError for DomainError {
    fn code(&self) -> u16 {
        match self {
            DomainError::DomainNotFound => 1101,
            DomainError::SingleDomainOnly => 1104,
            DomainError::DatabaseError(_) => 1198,
        }
    }

    fn message(&self) -> String {
        format!("{}", self)
    }
}

impl From<DomainError> for AppError {
    fn from(err: DomainError) -> Self {
        AppError::new(err.code(), err.message())
    }
}

impl From<sea_orm::DbErr> for DomainError {
    fn from(err: sea_orm::DbErr) -> Self {
        DomainError::DatabaseError(err.to_string())
    }
}

impl From<UserDirectoryError> for DomainError {
    fn from(err: UserDirectoryError) -> Self {
        match err {
            UserDirectoryError::DatabaseError(message) => DomainError::DatabaseError(message),
        }
    }
}
