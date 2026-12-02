//! 用户目录仓储
//!
//! 审计字段（`created_by` 等）落库的是用户 ID，"ID → 可读名称"的解析
//! 在管理后台多个服务之间是同一套查询与同一套名称口径，
//! 因此在这里实现一次，向内提供批量端口。

mod error;
mod ports;
mod sys_user_directory_adapter;

pub use error::UserDirectoryError;
pub use ports::UserDirectoryPort;
pub use sys_user_directory_adapter::SysUserDirectoryAdapter;

#[cfg(test)]
pub use ports::MockUserDirectoryPort;
