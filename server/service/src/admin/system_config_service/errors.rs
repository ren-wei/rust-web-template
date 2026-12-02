//! 系统配置管理服务错误定义

use server_core::web::error::{ApiError, AppError};
use thiserror::Error;

/// 系统配置管理错误
#[derive(Error, Debug)]
pub enum SystemConfigError {
    /// 不允许通过后台修改的配置键
    #[error("配置项不存在或不可修改: {0}")]
    UnknownConfigKey(String),
    /// 配置值格式 / 范围非法
    #[error("配置值非法: {0}")]
    InvalidConfigValue(String),
    /// 数据库错误
    #[error("数据库错误: {0}")]
    DatabaseError(String),
}

impl ApiError for SystemConfigError {
    fn code(&self) -> u16 {
        match self {
            SystemConfigError::UnknownConfigKey(_) => 1940,
            SystemConfigError::InvalidConfigValue(_) => 1941,
            SystemConfigError::DatabaseError(_) => 1942,
        }
    }

    fn message(&self) -> String {
        format!("{}", self)
    }
}

impl From<SystemConfigError> for AppError {
    fn from(err: SystemConfigError) -> Self {
        AppError::new(err.code(), err.message())
    }
}

impl From<sea_orm::DbErr> for SystemConfigError {
    fn from(err: sea_orm::DbErr) -> Self {
        SystemConfigError::DatabaseError(err.to_string())
    }
}
