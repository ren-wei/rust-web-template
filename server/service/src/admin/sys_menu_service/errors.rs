//! 系统菜单服务错误定义

use server_core::web::error::{ApiError, AppError};
use thiserror::Error;

use crate::admin::helper::user_directory::UserDirectoryError;

/// 系统菜单服务错误
#[derive(Error, Debug)]
pub enum MenuError {
    /// 菜单不存在
    #[error("菜单不存在")]
    MenuNotFound,

    /// 菜单路由名称重复
    #[error("菜单路由名称已存在")]
    DuplicateRouteName,

    /// 数据库错误
    #[error("数据库错误: {0}")]
    DatabaseError(String),
}

impl ApiError for MenuError {
    fn code(&self) -> u16 {
        match self {
            MenuError::MenuNotFound => 1201,
            MenuError::DuplicateRouteName => 1202,
            MenuError::DatabaseError(_) => 1298,
        }
    }

    fn message(&self) -> String {
        format!("{}", self)
    }
}

impl From<MenuError> for AppError {
    fn from(err: MenuError) -> Self {
        AppError::new(err.code(), err.message())
    }
}

impl From<sea_orm::DbErr> for MenuError {
    fn from(err: sea_orm::DbErr) -> Self {
        MenuError::DatabaseError(err.to_string())
    }
}

impl From<UserDirectoryError> for MenuError {
    fn from(err: UserDirectoryError) -> Self {
        match err {
            UserDirectoryError::DatabaseError(message) => MenuError::DatabaseError(message),
        }
    }
}
