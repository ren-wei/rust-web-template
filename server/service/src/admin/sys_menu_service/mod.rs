//! 系统菜单服务模块
//! 使用依赖注入和端口-适配器模式进行依赖隔离
//!
//! 提供系统菜单的树形查询、常量路由与编辑功能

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
pub use adapters::SysMenuRepositoryAdapter;
pub use errors::MenuError;
pub use ports::SysMenuRepositoryPort;
pub use service::{SysMenuService, TMenuService};

/// 创建默认的系统菜单服务实例
/// 使用具体的适配器实现
pub fn create_default_menu_service() -> SysMenuService {
    SysMenuService::new(
        Box::new(SysMenuRepositoryAdapter::new()),
        Box::new(SysUserDirectoryAdapter::new()),
    )
}
