//! 登录日志服务错误定义

use server_core::web::error::{ApiError, AppError};
use thiserror::Error;

/// 登录日志服务错误
#[derive(Error, Debug)]
pub enum LoginLogError {
    /// 数据库错误
    #[error("数据库错误: {0}")]
    DatabaseError(String),
}

impl ApiError for LoginLogError {
    fn code(&self) -> u16 {
        match self {
            LoginLogError::DatabaseError(_) => 1618,
        }
    }

    fn message(&self) -> String {
        format!("{}", self)
    }
}

impl From<LoginLogError> for AppError {
    fn from(err: LoginLogError) -> Self {
        AppError::new(err.code(), err.message())
    }
}

impl From<sea_orm::DbErr> for LoginLogError {
    fn from(err: sea_orm::DbErr) -> Self {
        LoginLogError::DatabaseError(err.to_string())
    }
}
