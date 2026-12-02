use serde::Deserialize;

/// 站点配置
///
/// 邮件里的链接必须指向用户实际使用的主域站点，不能按服务端域名拼——
/// 生产、测试和本机开发是三套不同地址。
#[derive(Debug, Clone, Deserialize)]
pub struct SiteConfig {
    /// 前台站根地址（不带末尾斜杠）
    pub web_base_url: String,

    /// 管理后台根地址（不带末尾斜杠）
    ///
    /// 后台专用链接（提醒邮件里的详情链接等）必须指向后台，不能拿 `web_base_url` 拼。
    #[serde(default = "default_admin_base_url")]
    pub admin_base_url: String,

    /// 是否发送事务性邮件（任务结果通知等）
    ///
    /// 本机 / 集成测试默认关掉，避免测试数据真的投递到外部邮箱；
    /// 生产配置里打开。可用 `APP__SITE__EMAIL_NOTIFICATIONS_ENABLED` 覆盖。
    #[serde(default)]
    pub email_notifications_enabled: bool,

    /// 客服 / 举报接收邮箱
    ///
    /// 举报落库后只向这里发运营提醒；应用内展示的客服邮箱也以该值为准。
    #[serde(default = "default_support_email")]
    pub support_email: String,
}

fn default_support_email() -> String {
    "support@example.com".to_string()
}

fn default_admin_base_url() -> String {
    "https://admin.example.com".to_string()
}
