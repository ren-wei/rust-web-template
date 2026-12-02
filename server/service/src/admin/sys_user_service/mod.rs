//! 系统用户服务模块
//! 使用依赖注入和端口-适配器模式进行依赖隔离
//!
//! 提供系统用户的分页查询、创建、详情、更新、删除等功能

mod adapters;
mod errors;
pub mod input;
pub mod output;
mod ports;
mod service;

#[cfg(test)]
mod tests;

use crate::admin::helper::user_directory::SysUserDirectoryAdapter;

// 导出主要类型
pub use adapters::SysUserRepositoryAdapter;
pub use errors::UserError;
pub use ports::SysUserRepositoryPort;
pub use service::{SysUserService, TUserService};

/// 创建默认的系统用户服务实例
/// 使用具体的适配器实现
pub fn create_default_user_service() -> SysUserService {
    SysUserService::new(
        Box::new(SysUserRepositoryAdapter::new()),
        Box::new(SysUserDirectoryAdapter::new()),
    )
}
