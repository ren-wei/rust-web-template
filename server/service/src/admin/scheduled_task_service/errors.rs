//! 定时任务执行记录服务错误。

use server_core::web::error::{ApiError, AppError};
use thiserror::Error;

#[derive(Error, Debug)]
pub enum ScheduledTaskError {
    #[error("数据库错误: {0}")]
    DatabaseError(String),
}

impl ApiError for ScheduledTaskError {
    fn code(&self) -> u16 {
        match self {
            Self::DatabaseError(_) => 1928,
        }
    }

    fn message(&self) -> String {
        self.to_string()
    }
}

impl From<ScheduledTaskError> for AppError {
    fn from(err: ScheduledTaskError) -> Self {
        AppError::new(err.code(), err.message())
    }
}

impl From<sea_orm::DbErr> for ScheduledTaskError {
    fn from(err: sea_orm::DbErr) -> Self {
        Self::DatabaseError(err.to_string())
    }
}
