use serde::Deserialize;

/// 跨域配置
///
/// 浏览器从页面域名（`www.example.com` / `admin.example.com`）
/// 请求独立 API 域名时会触发 CORS；生产与测试环境只允许明确列出的来源。
#[derive(Debug, Clone, Deserialize)]
pub struct CorsConfig {
    /// 允许的页面来源（协议 + 域名 + 端口，不带末尾斜杠）
    pub allowed_origins: Vec<String>,

    /// 预检结果缓存时间（秒）
    #[serde(default = "default_max_age_seconds")]
    pub max_age_seconds: u64,
}

fn default_max_age_seconds() -> u64 {
    600
}
