//! 系统域服务模块
//! 使用依赖注入和端口-适配器模式进行依赖隔离
//!
//! 提供系统域的分页查询与详情；系统已收敛为单域，创建/修改/删除一律拒绝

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
pub use adapters::SysDomainRepositoryAdapter;
pub use errors::DomainError;
pub use ports::SysDomainRepositoryPort;
pub use service::{SysDomainService, TDomainService};

/// 创建默认的系统域服务实例
/// 使用具体的适配器实现
pub fn create_default_domain_service() -> SysDomainService {
    SysDomainService::new(
        Box::new(SysDomainRepositoryAdapter::new()),
        Box::new(SysUserDirectoryAdapter::new()),
    )
}
