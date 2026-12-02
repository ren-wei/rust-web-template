//! 系统角色服务模块
//! 使用依赖注入和端口-适配器模式进行依赖隔离
//!
//! 提供系统角色的分页查询、创建、详情、更新、删除等功能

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
pub use adapters::SysRoleRepositoryAdapter;
pub use errors::RoleError;
pub use ports::SysRoleRepositoryPort;
pub use service::{SysRoleService, TRoleService};

/// 创建默认的系统角色服务实例
/// 使用具体的适配器实现
pub fn create_default_role_service() -> SysRoleService {
    SysRoleService::new(
        Box::new(SysRoleRepositoryAdapter::new()),
        Box::new(SysUserDirectoryAdapter::new()),
    )
}
