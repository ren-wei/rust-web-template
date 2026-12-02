use serde::Deserialize;

/// SMTP 配置
#[derive(Debug, Clone, Deserialize)]
pub struct SmtpConfig {
    /// SMTP 服务器地址
    pub host: String,
    /// SMTP 服务器端口
    pub port: u16,
    /// 发件人邮箱
    pub username: String,
    /// 发件人密码或授权码
    pub password: String,
    /// 发件人显示名称
    pub from_name: String,
    /// 发件人邮箱地址
    pub from_email: String,
}

/// 阿里云短信配置
#[derive(Debug, Clone, Deserialize)]
pub struct AliyunSmsConfig {
    /// 阿里云 AccessKey ID
    pub access_key_id: String,
    /// 阿里云 AccessKey Secret
    pub access_key_secret: String,
    /// 短信签名
    pub sign_name: String,
    /// 短信模板代码
    pub template_code: String,
    /// 短信服务 Endpoint
    #[serde(default = "default_sms_endpoint")]
    pub endpoint: String,
}

fn default_sms_endpoint() -> String {
    "https://dysmsapi.aliyuncs.com".to_string()
}

/// 验证码配置
#[derive(Debug, Clone, Deserialize)]
pub struct VerificationConfig {
    /// 验证码长度（默认6位）
    #[serde(default = "default_code_length")]
    pub code_length: usize,

    /// 验证码有效期（秒，默认300秒=5分钟）
    #[serde(default = "default_expire_seconds")]
    pub expire_seconds: u64,

    /// 发送频率限制（秒，默认60秒）
    #[serde(default = "default_rate_limit_seconds")]
    pub rate_limit_seconds: u64,

    /// SMTP 配置（可选，用于邮件验证码）
    pub smtp_config: Option<SmtpConfig>,

    /// 短信配置（可选，用于短信验证码）
    pub sms_config: Option<AliyunSmsConfig>,
}

impl Default for VerificationConfig {
    fn default() -> Self {
        Self {
            code_length: default_code_length(),
            expire_seconds: default_expire_seconds(),
            rate_limit_seconds: default_rate_limit_seconds(),
            smtp_config: None,
            sms_config: None,
        }
    }
}

fn default_code_length() -> usize {
    6
}

fn default_expire_seconds() -> u64 {
    300 // 5分钟
}

fn default_rate_limit_seconds() -> u64 {
    60 // 60秒
}
