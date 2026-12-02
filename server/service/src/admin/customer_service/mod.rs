//! 用户（前台注册用户）运营服务模块
//! 使用依赖注入和端口-适配器模式进行依赖隔离
//!
//! 提供注册用户的分页查询、详情与启用/禁用能力

mod adapters;
mod errors;
pub mod input;
pub mod output;
mod ports;
mod service;

// 导出主要类型
pub use adapters::{CustomerRepositoryAdapter, RedisCustomerPresenceAdapter};
pub use errors::CustomerError;
pub use ports::{CustomerPresencePort, CustomerRepositoryPort};
pub use service::{CustomerService, TCustomerService};

/// 创建默认的用户运营服务实例
/// 使用具体的适配器实现
pub fn create_default_customer_service() -> CustomerService {
    CustomerService::new(
        Box::new(CustomerRepositoryAdapter::new()),
        Box::new(RedisCustomerPresenceAdapter::new()),
    )
}
