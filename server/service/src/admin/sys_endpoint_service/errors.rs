//! 系统端点服务错误定义

use server_core::web::error::{ApiError, AppError};
use thiserror::Error;

/// 系统端点服务错误
#[derive(Error, Debug)]
pub enum EndpointError {
    /// 数据库错误
    #[error("数据库错误: {0}")]
    DatabaseError(String),
}

impl ApiError for EndpointError {
    fn code(&self) -> u16 {
        match self {
            EndpointError::DatabaseError(_) => 1998,
        }
    }

    fn message(&self) -> String {
        format!("{}", self)
    }
}

impl From<EndpointError> for AppError {
    fn from(err: EndpointError) -> Self {
        AppError::new(err.code(), err.message())
    }
}

impl From<sea_orm::DbErr> for EndpointError {
    fn from(err: sea_orm::DbErr) -> Self {
        EndpointError::DatabaseError(err.to_string())
    }
}
