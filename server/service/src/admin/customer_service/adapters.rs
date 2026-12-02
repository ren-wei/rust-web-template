//! 用户运营仓库适配器模块

pub mod customer_presence_adapter;
pub mod customer_repository_adapter;

pub use customer_presence_adapter::RedisCustomerPresenceAdapter;
pub use customer_repository_adapter::CustomerRepositoryAdapter;
