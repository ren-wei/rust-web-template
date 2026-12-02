//! SMTP 邮件传输与邮箱地址处理。
//!
//! 只负责收件人校验、lettre 消息构建和实际投递；模板渲染在
//! `email_templates`，配置与渠道选择在 `NotificationService`。邮箱列表配置的
//! 解析与规范化也在这里，二者共用同一套地址规则。

use std::collections::BTreeSet;

use lettre::{
    AsyncSmtpTransport, AsyncTransport, Message, message::header::ContentType,
    transport::smtp::authentication::Credentials,
};
use server_config::model::SmtpConfig;
use server_global::{project_error, project_warn};
use tracing::instrument;

use super::email_templates;
use super::{EmailMessage, NotificationError, SendResult};

/// 邮件传输服务。
#[derive(Clone)]
pub struct EmailService {
    config: SmtpConfig,
}

impl EmailService {
    /// 创建邮件服务并确保模板已加载。
    #[instrument(skip_all)]
    pub fn new(config: SmtpConfig) -> Result<Self, NotificationError> {
        email_templates::init_templates()?;
        Ok(Self { config })
    }

    /// 发送一封已完成渲染的邮件。
    #[instrument(skip(self, message), fields(to = %message.to, subject = %message.subject))]
    pub async fn send(&self, message: EmailMessage) -> Result<SendResult, NotificationError> {
        let to_email = message.to.clone();
        if !is_valid_email(&message.to) {
            project_warn!("Email rejected: invalid recipient address, to_email={to_email}");
            return Err(NotificationError::InvalidRecipient(message.to));
        }

        let email = Message::builder()
            .from(
                format!("{} <{}>", self.config.from_name, self.config.from_email)
                    .parse()
                    .map_err(|err| {
                        project_error!(
                            "Failed to build email: invalid sender address, from={}, err={err}",
                            self.config.from_email
                        );
                        NotificationError::EmailError(format!("无效的from地址: {err}"))
                    })?,
            )
            .to(message.to.parse().map_err(|err| {
                project_error!(
                    "Failed to build email: invalid recipient address, to={to_email}, err={err}"
                );
                NotificationError::EmailError(format!("无效的to地址: {err}"))
            })?)
            .subject(message.subject)
            .header(ContentType::TEXT_HTML)
            .body(message.html)
            .map_err(|err| {
                project_error!("Failed to build email: to={to_email}, err={err}");
                NotificationError::EmailError(format!("构建邮件失败: {err}"))
            })?;

        let creds = Credentials::new(self.config.username.clone(), self.config.password.clone());
        let mailer = if self.config.port == 465 {
            let tls_params =
                lettre::transport::smtp::client::TlsParameters::new(self.config.host.clone())
                    .map_err(|err| {
                        project_error!(
                            "Email TLS configuration error: host={}, err={err}",
                            self.config.host
                        );
                        NotificationError::EmailError(format!("TLS配置错误: {err}"))
                    })?;
            AsyncSmtpTransport::<lettre::Tokio1Executor>::relay(&self.config.host)
                .map_err(|err| {
                    project_error!(
                        "SMTP server configuration error: host={}, port={}, err={err}",
                        self.config.host,
                        self.config.port
                    );
                    NotificationError::EmailError(format!("SMTP服务器配置错误: {err}"))
                })?
                .credentials(creds)
                .port(self.config.port)
                .tls(lettre::transport::smtp::client::Tls::Wrapper(tls_params))
                .build()
        } else {
            AsyncSmtpTransport::<lettre::Tokio1Executor>::relay(&self.config.host)
                .map_err(|err| {
                    project_error!(
                        "SMTP server configuration error: host={}, port={}, err={err}",
                        self.config.host,
                        self.config.port
                    );
                    NotificationError::EmailError(format!("SMTP服务器配置错误: {err}"))
                })?
                .credentials(creds)
                .port(self.config.port)
                .build()
        };

        let result = mailer.send(email).await.map_err(|err| {
            project_error!("Failed to send email: to={to_email}, err={err}");
            NotificationError::EmailError(format!("发送邮件失败: {err}"))
        })?;

        Ok(SendResult {
            message: "邮件发送成功".to_string(),
            message_id: Some(format!("{result:?}")),
        })
    }
}

/// 严格校验并规范化逗号分隔的邮箱列表。
///
/// 通用工具：新增“多个邮箱”类系统配置项时配合校验器使用。
#[allow(dead_code)]
///
/// 空字符串合法（表示不发送提醒）；英文逗号与中文逗号都支持；
/// 去空白、去空项、大小写不敏感去重，输出统一用 `", "` 连接。
pub fn normalize_email_list(raw: &str) -> Result<String, String> {
    Ok(parse_email_list(raw)?.join(", "))
}

/// 严格解析邮箱列表配置：非法项或重复项直接报错。
#[allow(dead_code)]
pub fn parse_email_list(raw: &str) -> Result<Vec<String>, String> {
    let mut seen = BTreeSet::new();
    let mut emails = Vec::new();

    for item in raw.split([',', '，']) {
        let item = item.trim();
        if item.is_empty() {
            continue;
        }
        if !is_valid_email(item) {
            project_warn!("Invalid notification email config: {item}");
            return Err(format!("「{item}」不是合法邮箱"));
        }
        if !seen.insert(item.to_ascii_lowercase()) {
            project_warn!("Duplicate review notification email: {item}");
            return Err(format!("邮箱重复：{item}"));
        }
        emails.push(item.to_string());
    }

    Ok(emails)
}

fn is_valid_email(email: &str) -> bool {
    if email.len() > 254 || !email.is_ascii() {
        return false;
    }

    let Some((local, domain)) = email.split_once('@') else {
        return false;
    };
    if local.is_empty()
        || local.len() > 64
        || local.starts_with('.')
        || local.ends_with('.')
        || local.contains("..")
        || !local
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || "!#$%&'*+/=?^_`{|}~.-".contains(ch))
    {
        return false;
    }

    !domain.is_empty()
        && domain.contains('.')
        && !domain.starts_with('.')
        && !domain.ends_with('.')
        && !domain.contains("..")
        && domain.split('.').all(|label| {
            !label.is_empty()
                && !label.starts_with('-')
                && !label.ends_with('-')
                && label
                    .chars()
                    .all(|ch| ch.is_ascii_alphanumeric() || ch == '-')
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_config_is_allowed() {
        assert_eq!(normalize_email_list("   ").unwrap(), "");
        assert!(parse_email_list("").unwrap().is_empty());
    }

    #[test]
    fn accepts_both_comma_styles_and_normalizes_spacing() {
        assert_eq!(
            normalize_email_list("a@example.com， b@example.com ,, ").unwrap(),
            "a@example.com, b@example.com"
        );
    }

    #[test]
    fn rejects_invalid_addresses_and_duplicates() {
        assert!(normalize_email_list("not-an-email").is_err());
        assert!(normalize_email_list("a@example.com, A@EXAMPLE.COM").is_err());
    }

    #[test]
    fn strict_parse_returns_valid_values_and_rejects_bad_ones() {
        assert_eq!(
            parse_email_list("a@example.com, b@example.com").unwrap(),
            vec!["a@example.com".to_string(), "b@example.com".to_string()]
        );
        assert!(parse_email_list("a@example.com, bad").is_err());
        assert!(parse_email_list("a@example.com, A@EXAMPLE.COM").is_err());
    }
}
