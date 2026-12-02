//! AccessKey 服务模块
//! 使用依赖注入和端口-适配器模式进行依赖隔离
//!
//! 提供 AccessKey 的分页查询、创建、删除及初始化注册等功能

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
pub use adapters::SysAccessKeyRepositoryAdapter;
pub use errors::AccessKeyError;
pub use ports::SysAccessKeyRepositoryPort;
pub use service::{SysAccessKeyService, TAccessKeyService, api_key_validate_listener};

/// 创建默认的 AccessKey 服务实例
/// 使用具体的适配器实现
pub fn create_default_access_key_service() -> SysAccessKeyService {
    SysAccessKeyService::new(
        Box::new(SysAccessKeyRepositoryAdapter::new()),
        Box::new(SysUserDirectoryAdapter::new()),
    )
}
