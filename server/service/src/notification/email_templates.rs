//! 邮件模板加载与消息构造。
//!
//! 本模块只做纯渲染：把业务 DTO 转换成 [`EmailMessage`]，不读取全局配置、
//! 不创建 SMTP 连接，也不发送邮件。模板只在首次初始化时读取一次。
//! 新增业务邮件时：在 `server/resources/email_templates/` 放模板文件，
//! 在这里加一个 `OnceLock` 缓存与一个 `*_message` 构造函数即可。

use std::fs;
use std::sync::OnceLock;

use server_global::project_error;

use super::{EmailMessage, NotificationError};

const VERIFICATION_TEMPLATE_PATH: &str = "server/resources/email_templates/verification_email.html";

static VERIFICATION_TEMPLATE: OnceLock<String> = OnceLock::new();

/// 加载全部邮件模板。重复调用只会读取一次。
pub fn init_templates() -> Result<(), NotificationError> {
    load_template(VERIFICATION_TEMPLATE_PATH, &VERIFICATION_TEMPLATE)?;
    Ok(())
}

fn load_template(path: &str, cache: &'static OnceLock<String>) -> Result<(), NotificationError> {
    if cache.get().is_some() {
        return Ok(());
    }

    let template = fs::read_to_string(path).map_err(|err| {
        project_error!("Failed to load email template: path={path}, err={err}");
        NotificationError::EmailError(format!("加载邮件模板失败: {err}"))
    })?;
    cache.set(template).map_err(|_| {
        project_error!("Failed to initialize email template cache: path={path}");
        NotificationError::EmailError("邮件模板缓存初始化失败".to_string())
    })?;
    Ok(())
}

fn loaded_template(
    cache: &'static OnceLock<String>,
    name: &str,
) -> Result<&'static str, NotificationError> {
    cache.get().map(String::as_str).ok_or_else(|| {
        project_error!("Email template not initialized: {name}");
        NotificationError::EmailError(format!("邮件模板未初始化: {name}"))
    })
}

/// 验证码邮件。
pub fn verification_message(
    to_email: &str,
    code: &str,
    purpose: &str,
) -> Result<EmailMessage, NotificationError> {
    let template = loaded_template(&VERIFICATION_TEMPLATE, "verification_email")?;
    let purpose_name = purpose_name(purpose);
    Ok(EmailMessage {
        to: to_email.to_string(),
        subject: format!("【验证码】您的{purpose_name}验证码"),
        html: template
            .replace("{purpose}", &purpose_name)
            .replace("{code}", code),
    })
}

fn purpose_name(purpose: &str) -> String {
    match purpose {
        "register" => "注册",
        "reset_password" => "重置密码",
        "bind_email" => "绑定邮箱",
        "login" => "登录",
        _ => "验证",
    }
    .to_string()
}

/// 单次扫描替换模板占位符（值里即使带占位符也不会被二次替换）。
///
/// 预留：新增带占位符的业务邮件模板时通过它渲染。
#[allow(dead_code)]
fn render_template(template: &str, values: &[(&str, &str)]) -> String {
    let mut rendered = String::with_capacity(template.len());
    let mut rest = template;

    while let Some(start) = rest.find("{{") {
        rendered.push_str(&rest[..start]);
        let after_start = &rest[start + 2..];
        let Some(end) = after_start.find("}}") else {
            rendered.push_str(&rest[start..]);
            return rendered;
        };

        let key = &after_start[..end];
        match values.iter().find(|(candidate, _)| *candidate == key) {
            Some((_, value)) => rendered.push_str(value),
            None => {
                rendered.push_str("{{");
                rendered.push_str(key);
                rendered.push_str("}}");
            },
        }
        rest = &after_start[end + 2..];
    }

    rendered.push_str(rest);
    rendered
}

#[allow(dead_code)]
fn escape_html(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escapes_user_controlled_html() {
        assert_eq!(escape_html("<b>a&b</b>"), "&lt;b&gt;a&amp;b&lt;/b&gt;");
    }

    #[test]
    fn placeholders_are_replaced_once() {
        let rendered = render_template("{{name}} / {{url}}", &[("name", "{{url}}"), ("url", "/x")]);
        assert_eq!(rendered, "{{url}} / /x");
    }
}
