//! Verification Service 模块
//! 使用依赖注入和端口-适配器模式进行依赖隔离

mod adapters;
mod errors;
mod ports;
mod service;

// 导出主要类型
pub use adapters::{GlobalConfigAdapter, NotificationServiceAdapter, RedisCodeStorageAdapter};
pub use errors::AppVerificationError;
pub use ports::ConfigPort;
pub use service::AppVerificationService;
pub use service::TAppVerificationService;

// 测试时导出 mock
#[cfg(test)]
#[allow(unused_imports)]
pub use service::MockTAppVerificationService;

use std::sync::Arc;

use server_config::model::VerificationConfig;
use server_global::global;

use crate::notification::NotificationService;

/// 获取验证码配置
pub async fn get_verification_config() -> Result<Arc<VerificationConfig>, AppVerificationError> {
    global::get_config::<VerificationConfig>()
        .await
        .ok_or(AppVerificationError::VerificationNotConfig)
}

/// 创建默认的 VerificationService 实例
/// 使用具体的适配器实现
pub async fn create_default_verification_service()
-> Result<AppVerificationService, AppVerificationError> {
    let config_adapter = GlobalConfigAdapter::new();
    let config = config_adapter
        .get_verification_config()
        .await
        .map_err(|_| AppVerificationError::ConfigError("获取验证码配置失败".to_string()))?;

    let storage = Box::new(RedisCodeStorageAdapter::new());
    let notification = Box::new(
        NotificationServiceAdapter::from_config(&config)
            .map_err(|e| AppVerificationError::ConfigError(e.to_string()))?,
    );

    Ok(AppVerificationService::new(
        (*config).clone(),
        storage,
        notification,
    ))
}

/// 用启动装配已装配的通知服务创建验证码服务。
pub async fn create_default_verification_service_with_notification(
    notification: Arc<NotificationService>,
) -> Result<AppVerificationService, AppVerificationError> {
    let config = get_verification_config().await?;
    let storage = Box::new(RedisCodeStorageAdapter::new());
    let notification = Box::new(NotificationServiceAdapter::new(notification));
    Ok(AppVerificationService::new(
        (*config).clone(),
        storage,
        notification,
    ))
}

/// 从配置创建 VerificationService 实例
pub fn create_verification_service_with_config(
    config: VerificationConfig,
) -> Result<AppVerificationService, AppVerificationError> {
    let storage = Box::new(RedisCodeStorageAdapter::new());
    let notification = Box::new(
        NotificationServiceAdapter::from_config(&config)
            .map_err(|e| AppVerificationError::ConfigError(e.to_string()))?,
    );

    Ok(AppVerificationService::new(config, storage, notification))
}
