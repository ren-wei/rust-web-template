//! 系统角色服务错误定义

use server_core::web::error::{ApiError, AppError};
use thiserror::Error;

use crate::admin::helper::user_directory::UserDirectoryError;

/// 系统角色服务错误
#[derive(Error, Debug)]
pub enum RoleError {
    /// 角色不存在
    #[error("角色不存在")]
    RoleNotFound,

    /// 角色编码重复
    #[error("角色编码已存在")]
    DuplicateRoleCode,

    /// 数据库错误
    #[error("数据库错误: {0}")]
    DatabaseError(String),
}

impl ApiError for RoleError {
    fn code(&self) -> u16 {
        match self {
            RoleError::RoleNotFound => 1301,
            RoleError::DuplicateRoleCode => 1302,
            RoleError::DatabaseError(_) => 1398,
        }
    }

    fn message(&self) -> String {
        format!("{}", self)
    }
}

impl From<RoleError> for AppError {
    fn from(err: RoleError) -> Self {
        AppError::new(err.code(), err.message())
    }
}

impl From<sea_orm::DbErr> for RoleError {
    fn from(err: sea_orm::DbErr) -> Self {
        RoleError::DatabaseError(err.to_string())
    }
}

impl From<UserDirectoryError> for RoleError {
    fn from(err: UserDirectoryError) -> Self {
        match err {
            UserDirectoryError::DatabaseError(message) => RoleError::DatabaseError(message),
        }
    }
}
