//! 系统组织服务模块
//! 使用依赖注入和端口-适配器模式进行依赖隔离
//!
//! 提供系统组织的分页查询功能

mod adapters;
mod errors;
pub mod input;
mod ports;
mod service;

// 导出主要类型
pub use adapters::SysOrganizationRepositoryAdapter;
pub use errors::OrganizationError;
pub use ports::SysOrganizationRepositoryPort;
pub use service::{SysOrganizationService, TOrganizationService};

/// 创建默认的系统组织服务实例
/// 使用具体的适配器实现
pub fn create_default_organization_service() -> SysOrganizationService {
    SysOrganizationService::new(Box::new(SysOrganizationRepositoryAdapter::new()))
}
