//! 系统用户服务错误定义

use server_core::web::error::{ApiError, AppError};
use thiserror::Error;

use crate::admin::helper::user_directory::UserDirectoryError;

/// 系统用户服务错误
#[derive(Error, Debug)]
pub enum UserError {
    /// 用户不存在
    #[error("用户不存在")]
    UserNotFound,

    /// 密码错误
    #[error("密码错误")]
    WrongPassword,

    /// 认证失败
    #[error("认证失败")]
    AuthenticationFailed,

    /// 用户名已存在
    #[error("用户名已存在")]
    UsernameAlreadyExists,

    /// 用户状态无效
    #[error("用户状态无效")]
    InvalidUserStatus,

    /// 预置账号不允许删除
    #[error("预置账号不允许删除")]
    BuiltInUserNotAllowed,

    /// 系统已收敛为单域，账号只能归属内置域
    #[error("系统账号只能归属内置域")]
    DomainNotAllowed,

    /// 角色不存在
    #[error("角色不存在")]
    RoleNotFound,

    /// 密码加密失败
    #[error("密码加密失败")]
    PasswordHashFailed,

    /// 数据库错误
    #[error("数据库错误: {0}")]
    DatabaseError(String),
}

impl ApiError for UserError {
    fn code(&self) -> u16 {
        match self {
            UserError::UserNotFound => 1501,
            UserError::WrongPassword => 1502,
            UserError::AuthenticationFailed => 1503,
            UserError::UsernameAlreadyExists => 1504,
            UserError::InvalidUserStatus => 1505,
            UserError::BuiltInUserNotAllowed => 1506,
            UserError::PasswordHashFailed => 1507,
            UserError::DomainNotAllowed => 1508,
            UserError::RoleNotFound => 1509,
            UserError::DatabaseError(_) => 1598,
        }
    }

    fn message(&self) -> String {
        format!("{}", self)
    }
}

impl From<UserError> for AppError {
    fn from(err: UserError) -> Self {
        AppError::new(err.code(), err.message())
    }
}

impl From<sea_orm::DbErr> for UserError {
    fn from(err: sea_orm::DbErr) -> Self {
        UserError::DatabaseError(err.to_string())
    }
}

impl From<UserDirectoryError> for UserError {
    fn from(err: UserDirectoryError) -> Self {
        match err {
            UserDirectoryError::DatabaseError(message) => UserError::DatabaseError(message),
        }
    }
}
