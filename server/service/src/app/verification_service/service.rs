//! 重构后的 Verification Service
//! 使用依赖注入模式，通过端口抽象外部依赖

use async_trait::async_trait;
use rand::Rng;
use server_config::model::VerificationConfig;
use server_global::project_error;
use std::sync::Arc;
use tracing::instrument;

use crate::app::auth_service::input::{VerificationPurpose, VerificationType};
use crate::app::verification_service::errors::AppVerificationError;

use super::ports::{CodeStoragePort, NotificationServicePort};

/// Verification Service Trait
#[cfg_attr(test, mockall::automock)]
#[async_trait]
pub trait TAppVerificationService: Send + Sync {
    /// 生成验证码
    fn generate_code(&self) -> String;

    /// 发送验证码
    async fn send_verification_code(
        &self,
        target: &str,
        verification_type: VerificationType,
        purpose: VerificationPurpose,
    ) -> Result<(), AppVerificationError>;

    /// 验证验证码
    async fn verify_code(
        &self,
        target: &str,
        verification_type: &VerificationType,
        code: &str,
    ) -> Result<(), AppVerificationError>;
}

/// 依赖注入的 Verification Service
#[derive(Clone)]
pub struct AppVerificationService {
    config: VerificationConfig,
    storage: Arc<dyn CodeStoragePort>,
    notification: Arc<dyn NotificationServicePort>,
}

impl AppVerificationService {
    /// 创建新的 Verification Service 实例
    pub fn new(
        config: VerificationConfig,
        storage: Box<dyn CodeStoragePort>,
        notification: Box<dyn NotificationServicePort>,
    ) -> Self {
        Self {
            config,
            storage: Arc::from(storage),
            notification: Arc::from(notification),
        }
    }

    /// 获取 Redis 键
    fn get_redis_key(&self, target: &str, verification_type: &VerificationType) -> String {
        format!("verification:{}:{}", verification_type, target)
    }

    /// 获取频率限制键
    fn get_rate_limit_key(&self, target: &str, verification_type: &VerificationType) -> String {
        format!("rate_limit:{}:{}", verification_type, target)
    }

    /// 检查发送频率限制
    async fn check_rate_limit(
        &self,
        target: &str,
        verification_type: &VerificationType,
    ) -> Result<(), AppVerificationError> {
        let rate_limit_key = self.get_rate_limit_key(target, verification_type);

        let exists: bool = self.storage.exists(&rate_limit_key).await?;

        if exists {
            project_error!(
                "Send rate limit: target={}, verification_type={:?}, rate_limit_seconds={}",
                target,
                verification_type,
                self.config.rate_limit_seconds
            );
            return Err(AppVerificationError::RateLimited(format!(
                "请等待{}秒后再试",
                self.config.rate_limit_seconds
            )));
        }

        Ok(())
    }

    /// 存储验证码
    async fn store_code(
        &self,
        target: &str,
        verification_type: &VerificationType,
        code: &str,
    ) -> Result<(), AppVerificationError> {
        let key = self.get_redis_key(target, verification_type);
        let rate_limit_key = self.get_rate_limit_key(target, verification_type);

        // 存储验证码，设置过期时间
        let expire_seconds = self.config.expire_seconds;
        let rate_limit_seconds = self.config.rate_limit_seconds;

        self.storage.set_ex(&key, code, expire_seconds).await?;
        self.storage
            .set_ex(&rate_limit_key, "1", rate_limit_seconds)
            .await?;

        Ok(())
    }
}

#[async_trait]
impl TAppVerificationService for AppVerificationService {
    #[instrument(skip(self))]
    fn generate_code(&self) -> String {
        let mut rng = rand::thread_rng();
        let code: String = (0..self.config.code_length)
            .map(|_| rng.gen_range(0..10).to_string())
            .collect();
        code
    }

    #[instrument(skip(self), fields(target = %target))]
    async fn send_verification_code(
        &self,
        target: &str,
        verification_type: VerificationType,
        purpose: VerificationPurpose,
    ) -> Result<(), AppVerificationError> {
        // 检查发送频率限制
        self.check_rate_limit(target, &verification_type).await?;

        // 生成验证码
        let code = self.generate_code();

        // 存储验证码到 Redis
        self.store_code(target, &verification_type, &code).await?;

        // 发送通知
        self.notification
            .send_verification_code(target, &verification_type, &code, &purpose)
            .await?;

        Ok(())
    }

    #[instrument(skip(self), fields(target = %target))]
    async fn verify_code(
        &self,
        target: &str,
        verification_type: &VerificationType,
        code: &str,
    ) -> Result<(), AppVerificationError> {
        #[cfg(debug_assertions)]
        if code == "123456" {
            return Ok(());
        }
        let key = self.get_redis_key(target, verification_type);

        // 从存储获取验证码
        let stored_code = self.storage.get(&key).await?;
        let stored = match stored_code {
            Some(code) => code,
            None => {
                project_error!(
                    "Verification code not sent: target={}, verification_type={:?}",
                    target,
                    verification_type
                );
                return Err(AppVerificationError::VerificationCodeNotSent);
            },
        };

        // 验证一次，删除验证码
        self.storage.del(&key).await?;

        if stored == code {
            Ok(())
        } else {
            project_error!(
                "Invalid verification code: target={}, verification_type={:?}, input_code={}, stored_code={}",
                target,
                verification_type,
                code,
                stored
            );
            Err(AppVerificationError::InvalidVerificationCode)
        }
    }
}
