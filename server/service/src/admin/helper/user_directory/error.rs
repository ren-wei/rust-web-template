//! 用户目录查询错误（中性，不依赖任何受众的错误类型）

use thiserror::Error;

/// 用户目录查询错误
#[derive(Error, Debug)]
pub enum UserDirectoryError {
    /// 数据库错误
    #[error("数据库错误: {0}")]
    DatabaseError(String),
}

impl From<sea_orm::DbErr> for UserDirectoryError {
    fn from(err: sea_orm::DbErr) -> Self {
        UserDirectoryError::DatabaseError(err.to_string())
    }
}
