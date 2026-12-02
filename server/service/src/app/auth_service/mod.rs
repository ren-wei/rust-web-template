//! Auth Service 模块
//! 使用依赖注入和端口-适配器模式进行依赖隔离

mod adapters;
mod errors;
pub mod input;
pub mod output;
mod ports;
mod service;

// 导出主要类型
use adapters::{
    GlobalConfigAdapter, JwtUtilsAdapter, RedisTokenStorageAdapter, SeaOrmUserRepositoryAdapter,
    SecureUtilPasswordAdapter,
};
pub use errors::AppAuthError;
pub use service::AppAuthService;
pub use service::TAppAuthService;

use crate::app::TAppVerificationService;
use std::sync::Arc;

/// 创建默认的 AppAuthService 实例
///
/// `verification_service` 是共享能力，由启动装配注入。
pub fn create_default_auth_service(
    verification_service: Arc<dyn TAppVerificationService>,
) -> AppAuthService {
    AppAuthService::new(
        Box::new(RedisTokenStorageAdapter::new()),
        Box::new(GlobalConfigAdapter::new()),
        Box::new(SecureUtilPasswordAdapter::new()),
        Box::new(JwtUtilsAdapter::new()),
        Box::new(SeaOrmUserRepositoryAdapter::new()),
        verification_service,
    )
}
