//! 系统授权服务错误定义

use server_core::web::error::{ApiError, AppError};
use thiserror::Error;

/// 系统授权服务错误
#[derive(Error, Debug)]
pub enum AuthorizationError {
    /// 域不存在
    #[error("域不存在")]
    DomainNotFound,

    /// 角色不存在
    #[error("角色不存在")]
    RoleNotFound,

    /// 角色 ID 非法
    #[error("角色 ID 非法")]
    InvalidRoleId,

    /// 未找到需要分配的权限
    #[error("未找到需要分配的权限")]
    PermissionsNotFound,

    /// 未找到需要分配的路由
    #[error("未找到需要分配的路由")]
    RoutesNotFound,

    /// 未找到需要分配的用户
    #[error("未找到需要分配的用户")]
    UsersNotFound,

    /// Casbin 策略操作失败
    #[error("Casbin 策略操作失败: {0}")]
    CasbinError(String),

    /// 数据库错误
    #[error("数据库错误: {0}")]
    DatabaseError(String),
}

impl ApiError for AuthorizationError {
    fn code(&self) -> u16 {
        match self {
            AuthorizationError::DomainNotFound => 1001,
            AuthorizationError::RoleNotFound => 1002,
            AuthorizationError::InvalidRoleId => 1003,
            AuthorizationError::PermissionsNotFound => 1004,
            AuthorizationError::RoutesNotFound => 1005,
            AuthorizationError::UsersNotFound => 1006,
            AuthorizationError::CasbinError(_) => 1007,
            AuthorizationError::DatabaseError(_) => 1098,
        }
    }

    fn message(&self) -> String {
        format!("{}", self)
    }
}

impl From<AuthorizationError> for AppError {
    fn from(err: AuthorizationError) -> Self {
        AppError::new(err.code(), err.message())
    }
}

impl From<sea_orm::DbErr> for AuthorizationError {
    fn from(err: sea_orm::DbErr) -> Self {
        AuthorizationError::DatabaseError(err.to_string())
    }
}
