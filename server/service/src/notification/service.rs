//! 统一通知投递门面。
//!
//! 业务侧只构造 [`EmailMessage`](super::EmailMessage) 等已渲染内容；本模块统一
//! 读取配置、选择渠道、校验可用性并投递。业务模板不进入这里。

use std::future::Future;

use server_config::model::{SiteConfig, VerificationConfig};
use server_global::{global, project_error, project_warn};
use tracing::{Instrument, instrument};

use super::email_service::EmailService;
use super::sms_service::SmsService;
use super::{EmailMessage, NotificationError, SendResult};

/// 通知渠道与应用配置的统一入口。
#[derive(Clone)]
pub struct NotificationService {
    site: Option<SiteConfig>,
    email: Option<EmailService>,
    sms: Option<SmsService>,
}

impl NotificationService {
    /// 仅从验证码配置装配渠道，不绑定站点配置。
    ///
    /// 验证码邮件 / 短信不受 `site.email_notifications_enabled` 控制，因此该入口
    /// 不要求 `SiteConfig`。
    #[instrument(skip_all)]
    pub fn from_verification_config(
        config: &VerificationConfig,
    ) -> Result<Self, NotificationError> {
        let email = config
            .smtp_config
            .clone()
            .map(EmailService::new)
            .transpose()
            .map_err(|err| {
                project_error!("Failed to initialize email channel: {err}");
                err
            })?;
        let sms = config.sms_config.clone().map(SmsService::new);
        Ok(Self {
            site: None,
            email,
            sms,
        })
    }

    /// 从全局站点与验证码配置装配。
    #[instrument]
    pub async fn from_global_config() -> Result<Self, NotificationError> {
        let site = global::get_config::<SiteConfig>().await.ok_or_else(|| {
            project_error!("Failed to assemble notification service: site config not initialized");
            NotificationError::ConfigError("站点配置未初始化".to_string())
        })?;
        let verification = global::get_config::<VerificationConfig>()
            .await
            .ok_or_else(|| {
                project_error!(
                    "Failed to assemble notification service: verification config not initialized"
                );
                NotificationError::ConfigError("验证码配置未初始化".to_string())
            })?;

        let mut service = Self::from_verification_config(verification.as_ref())?;
        service.site = Some((*site).clone());
        Ok(service)
    }

    /// 站点配置；验证码专用实例可能没有。
    pub fn site(&self) -> Option<&SiteConfig> {
        self.site.as_ref()
    }

    /// 客服 / 举报接收邮箱。
    pub fn support_email(&self) -> Option<&str> {
        self.site.as_ref().map(|site| site.support_email.as_str())
    }

    /// 是否允许发送事务性邮件（站点开关开启且 SMTP 已配置）。
    pub fn transactional_email_enabled(&self) -> bool {
        self.email.is_some()
            && self
                .site
                .as_ref()
                .is_some_and(|site| site.email_notifications_enabled)
    }

    /// 发送已渲染邮件。事务开关由调用方通过
    /// [`transactional_email_enabled`](Self::transactional_email_enabled) 判断。
    #[instrument(skip(self, message), fields(to = %message.to, subject = %message.subject))]
    pub async fn send_email(&self, message: EmailMessage) -> Result<SendResult, NotificationError> {
        let Some(email) = self.email.as_ref() else {
            project_error!("Failed to send email: SMTP is not enabled");
            return Err(NotificationError::ConfigError(
                "SMTP 配置未启用".to_string(),
            ));
        };
        email.send(message).await
    }

    /// 发送验证码短信。
    #[instrument(skip(self, code), fields(phone_number = %phone_number))]
    pub async fn send_sms_verification(
        &self,
        phone_number: &str,
        code: &str,
    ) -> Result<SendResult, NotificationError> {
        let Some(sms) = self.sms.as_ref() else {
            project_error!("Failed to send SMS: SMS config not enabled, phone={phone_number}");
            return Err(NotificationError::ConfigError("短信配置未启用".to_string()));
        };
        sms.send_verification_code(phone_number, code).await
    }
}

/// 在后台任务中执行 best-effort 通知。
///
/// 没有 Tokio runtime 或执行失败都只记日志；调用方不会收到错误，也不会被阻塞。
#[instrument(skip_all, fields(label = tracing::field::Empty))]
#[allow(dead_code)]
pub fn spawn_best_effort<F>(label: impl Into<String>, future: F)
where
    F: Future<Output = Result<(), String>> + Send + 'static,
{
    let label = label.into();
    tracing::Span::current().record("label", tracing::field::display(&label));
    let span = tracing::Span::current();
    let Ok(handle) = tokio::runtime::Handle::try_current() else {
        project_warn!("{label} not sent: no async runtime available");
        return;
    };
    handle.spawn(
        async move {
            if let Err(err) = future.await {
                project_warn!("{label} not sent: {err}");
            }
        }
        .instrument(span),
    );
}
