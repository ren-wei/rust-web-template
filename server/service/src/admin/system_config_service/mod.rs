//! 系统配置管理（后台运营）服务模块
//!
//! 后台「系统配置」页只维护白名单里的键（`service.rs` 的 `CONFIG_SPECS`）：
//! 未知键拒绝保存，库里缺行时回落代码默认值。模板不带业务配置项。

mod adapters;
mod errors;
pub mod input;
pub mod output;
mod ports;
mod service;
#[cfg(test)]
mod tests;

pub use adapters::AdminSystemConfigRepositoryAdapter;
pub use errors::SystemConfigError;
pub use ports::{SystemConfigRepositoryPort, SystemConfigRow, SystemConfigValue};
pub use service::{SystemConfigService, TSystemConfigService};

/// 创建默认的系统配置管理服务实例
pub fn create_default_system_config_service() -> SystemConfigService {
    SystemConfigService::new(Box::new(AdminSystemConfigRepositoryAdapter::new()))
}
