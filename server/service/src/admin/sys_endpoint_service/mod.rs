//! 系统端点服务模块
//! 使用依赖注入和端口-适配器模式进行依赖隔离
//!
//! 提供系统端点的同步、分页查询与树形展示功能

mod adapters;
mod errors;
pub mod input;
pub mod output;
mod ports;
mod service;

// 导出主要类型
pub use adapters::SysEndpointRepositoryAdapter;
pub use errors::EndpointError;
pub use ports::SysEndpointRepositoryPort;
pub use service::{SysEndpointService, TEndpointService};

/// 创建默认的系统端点服务实例
/// 使用具体的适配器实现
pub fn create_default_endpoint_service() -> SysEndpointService {
    SysEndpointService::new(Box::new(SysEndpointRepositoryAdapter::new()))
}
