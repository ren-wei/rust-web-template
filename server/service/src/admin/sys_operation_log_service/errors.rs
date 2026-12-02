//! 操作日志服务错误定义

use server_core::web::error::{ApiError, AppError};
use thiserror::Error;

/// 操作日志服务错误
#[derive(Error, Debug)]
pub enum OperationLogError {
    /// 数据库错误
    #[error("数据库错误: {0}")]
    DatabaseError(String),
}

impl ApiError for OperationLogError {
    fn code(&self) -> u16 {
        match self {
            OperationLogError::DatabaseError(_) => 1718,
        }
    }

    fn message(&self) -> String {
        format!("{}", self)
    }
}

impl From<OperationLogError> for AppError {
    fn from(err: OperationLogError) -> Self {
        AppError::new(err.code(), err.message())
    }
}

impl From<sea_orm::DbErr> for OperationLogError {
    fn from(err: sea_orm::DbErr) -> Self {
        OperationLogError::DatabaseError(err.to_string())
    }
}
