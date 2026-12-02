//! verification_service 的适配器实现
//! 将端口 trait 实现为具体的适配器

use std::sync::Arc;

use async_trait::async_trait;
use redis::AsyncCommands;
use server_global::project_error;

use crate::app::auth_service::input::{VerificationPurpose, VerificationType};
use server_config::model::VerificationConfig;

use crate::{
    app::verification_service::errors::AppVerificationError,
    helper::redis_helper::get_redis_connection,
    notification::{NotificationService, verification_message},
};

use super::ports::{CodeStoragePort, ConfigPort, NotificationServicePort};

/// Redis 验证码存储适配器
#[derive(Clone)]
pub struct RedisCodeStorageAdapter;

impl RedisCodeStorageAdapter {
    pub fn new() -> Self {
        Self
    }
}

#[async_trait]
impl CodeStoragePort for RedisCodeStorageAdapter {
    async fn get(&self, key: &str) -> Result<Option<String>, AppVerificationError> {
        let mut conn = get_redis_connection().await?;
        conn.get(key).await.map_err(Into::into)
    }

    async fn set_ex(
        &self,
        key: &str,
        value: &str,
        expire_seconds: u64,
    ) -> Result<(), AppVerificationError> {
        let mut conn = get_redis_connection().await?;
        conn.set_ex(key, value, expire_seconds)
            .await
            .map_err(Into::into)
    }

    async fn del(&self, key: &str) -> Result<(), AppVerificationError> {
        let mut conn = get_redis_connection().await?;
        let _: Result<usize, _> = conn.del(key).await;
        Ok(())
    }

    async fn exists(&self, key: &str) -> Result<bool, AppVerificationError> {
        let mut conn = get_redis_connection().await?;
        conn.exists(key).await.map_err(Into::into)
    }
}

impl Default for RedisCodeStorageAdapter {
    fn default() -> Self {
        Self::new()
    }
}

/// 全局配置适配器
#[derive(Clone)]
pub struct GlobalConfigAdapter;

impl GlobalConfigAdapter {
    pub fn new() -> Self {
        Self
    }
}

#[async_trait]
impl ConfigPort for GlobalConfigAdapter {
    async fn get_verification_config(
        &self,
    ) -> Result<Arc<VerificationConfig>, AppVerificationError> {
        super::get_verification_config().await
    }
}

impl Default for GlobalConfigAdapter {
    fn default() -> Self {
        Self::new()
    }
}

/// 通知服务适配器 - 根据类型选择邮件或短信
#[derive(Clone)]
pub struct NotificationServiceAdapter {
    notification: std::sync::Arc<NotificationService>,
}

impl NotificationServiceAdapter {
    pub fn new(notification: std::sync::Arc<NotificationService>) -> Self {
        Self { notification }
    }

    /// 从配置创建通知服务适配器
    pub fn from_config(config: &VerificationConfig) -> Result<Self, AppVerificationError> {
        let notification =
            NotificationService::from_verification_config(config).map_err(|err| {
                project_error!("Failed to initialize verification notification channel: {err}");
                AppVerificationError::from(err)
            })?;
        Ok(Self::new(std::sync::Arc::new(notification)))
    }
}

#[async_trait]
impl NotificationServicePort for NotificationServiceAdapter {
    async fn send_verification_code(
        &self,
        target: &str,
        verification_type: &VerificationType,
        code: &str,
        purpose: &VerificationPurpose,
    ) -> Result<(), AppVerificationError> {
        match verification_type {
            VerificationType::Email => {
                let message = verification_message(target, code, &purpose.to_string())?;
                self.notification.send_email(message).await?;
                Ok(())
            },
            VerificationType::Sms => {
                self.notification
                    .send_sms_verification(target, code)
                    .await?;
                Ok(())
            },
        }
    }
}
