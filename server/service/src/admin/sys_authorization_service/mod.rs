//! 系统授权服务模块
//! 使用依赖注入和端口-适配器模式进行依赖隔离
//!
//! 提供角色权限、路由与用户的分配功能

mod adapters;
mod errors;
pub mod input;
mod ports;
mod service;

// 导出主要类型
pub use adapters::SysAuthorizationRepositoryAdapter;
pub use errors::AuthorizationError;
pub use ports::SysAuthorizationRepositoryPort;
pub use service::{SysAuthorizationService, TAuthorizationService};

/// 创建默认的系统授权服务实例
/// 使用具体的适配器实现
pub fn create_default_authorization_service() -> SysAuthorizationService {
    SysAuthorizationService::new(Box::new(SysAuthorizationRepositoryAdapter::new()))
}
