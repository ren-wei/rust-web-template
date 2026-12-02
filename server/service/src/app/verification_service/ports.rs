//! verification_service 的端口（抽象接口）定义
//! 用于依赖隔离，将外部依赖抽象为 trait

use std::sync::Arc;

use async_trait::async_trait;
use server_config::model::VerificationConfig;

use crate::app::{
    auth_service::input::{VerificationPurpose, VerificationType},
    verification_service::errors::AppVerificationError,
};

/// 验证码存储端口 - 抽象存储层操作
#[async_trait]
pub trait CodeStoragePort: Send + Sync {
    /// 获取存储的值
    async fn get(&self, key: &str) -> Result<Option<String>, AppVerificationError>;

    /// 设置值并指定过期时间（秒）
    async fn set_ex(
        &self,
        key: &str,
        value: &str,
        expire_seconds: u64,
    ) -> Result<(), AppVerificationError>;

    /// 删除键
    async fn del(&self, key: &str) -> Result<(), AppVerificationError>;

    /// 检查键是否存在
    async fn exists(&self, key: &str) -> Result<bool, AppVerificationError>;
}

/// 配置端口 - 抽象配置获取
#[async_trait]
pub trait ConfigPort: Send + Sync {
    /// 获取验证码配置
    async fn get_verification_config(
        &self,
    ) -> Result<Arc<VerificationConfig>, AppVerificationError>;
}

/// 通知服务端口 - 抽象通知发送操作（邮件或短信）
#[async_trait]
pub trait NotificationServicePort: Send + Sync {
    /// 发送验证码通知
    async fn send_verification_code(
        &self,
        target: &str,
        verification_type: &VerificationType,
        code: &str,
        purpose: &VerificationPurpose,
    ) -> Result<(), AppVerificationError>;
}
