use server_core::web::error::{ApiError, AppError};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum AppAccountError {
    #[error("用户不存在")]
    UserNotFound,

    #[error("密码错误")]
    WrongPassword,

    #[error("请确认输入「注销账号」")]
    InvalidConfirmText,

    #[error("账号已完成注销")]
    AlreadyDeleted,

    #[error("注销原因最多 255 个字符")]
    InvalidReason,

    #[error("密码校验失败")]
    PasswordHashError,

    #[error("登录状态清理失败")]
    TokenRevocationError,

    #[error("配置错误")]
    ConfigError,

    #[error("数据库错误")]
    Database(#[from] sea_orm::DbErr),
}

impl ApiError for AppAccountError {
    fn code(&self) -> u16 {
        match self {
            Self::UserNotFound => 2301,
            Self::WrongPassword => 2302,
            Self::InvalidConfirmText => 2303,
            Self::AlreadyDeleted => 2304,
            Self::InvalidReason => 2305,
            Self::PasswordHashError => 2306,
            Self::TokenRevocationError => 2307,
            Self::ConfigError => 2308,
            Self::Database(_) => 2309,
        }
    }

    fn message(&self) -> String {
        self.to_string()
    }
}

impl From<AppAccountError> for AppError {
    fn from(err: AppAccountError) -> Self {
        AppError::new(err.code(), err.message())
    }
}
