//! 系统组织服务错误定义

use server_core::web::error::{ApiError, AppError};
use thiserror::Error;

/// 系统组织服务错误
#[derive(Error, Debug)]
pub enum OrganizationError {
    /// 数据库错误
    #[error("数据库错误: {0}")]
    DatabaseError(String),
}

impl ApiError for OrganizationError {
    fn code(&self) -> u16 {
        match self {
            OrganizationError::DatabaseError(_) => 1818,
        }
    }

    fn message(&self) -> String {
        format!("{}", self)
    }
}

impl From<OrganizationError> for AppError {
    fn from(err: OrganizationError) -> Self {
        AppError::new(err.code(), err.message())
    }
}

impl From<sea_orm::DbErr> for OrganizationError {
    fn from(err: sea_orm::DbErr) -> Self {
        OrganizationError::DatabaseError(err.to_string())
    }
}
