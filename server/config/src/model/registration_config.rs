use serde::Deserialize;

/// 前台用户注册策略配置
#[derive(Debug, Clone, Default, Deserialize)]
pub struct RegistrationConfig {
    /// 允许注册的邮箱后缀白名单
    ///
    /// 值可以写成 `example.com` 或 `@example.com`，匹配时忽略大小写并允许子域；
    /// 为空表示不限制邮箱后缀。
    #[serde(default)]
    pub email_suffix_whitelist: Vec<String>,
}
