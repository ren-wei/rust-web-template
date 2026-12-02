//! 通知服务模块 - 发送邮件和短信
//!
//! 分三层：[`NotificationService`] 负责读取配置、校验并投递邮件与短信；
//! `email_templates` 只做邮件消息渲染；
//! `*Notifier` 负责事件触发的 best-effort 通知。
//! SMTP 与短信发送分别由 `email_service`、`sms_service` 实现，子模块不对外暴露。

mod email_service;
mod email_templates;
mod service;
mod sms_service;

use thiserror::Error;

pub use email_service::{normalize_email_list, parse_email_list};
pub use email_templates::verification_message;
pub use service::NotificationService;

/// 已完成渲染的邮件消息。
///
/// 传输层不关心模板和业务字段，只接收最终收件人、主题和 HTML。
#[derive(Debug, Clone)]
pub struct EmailMessage {
    pub to: String,
    pub subject: String,
    pub html: String,
}

/// 通知错误
#[derive(Debug, Error)]
pub enum NotificationError {
    #[error("邮件发送失败: {0}")]
    EmailError(String),

    #[error("短信发送失败: {0}")]
    SmsError(String),

    #[error("配置错误: {0}")]
    ConfigError(String),

    #[error("无效的接收地址: {0}")]
    InvalidRecipient(String),

    #[error("未知错误: {0}")]
    Unknown(String),
}

/// 发送结果
#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
pub struct SendResult {
    pub message: String,
    pub message_id: Option<String>,
}
