use serde::Deserialize;

/// 系统日志（systemd journal）配置
///
/// 支持的环境变量：
/// - APP_SYSTEM_LOG_UNITS: 可查看的单元白名单（逗号分隔），第一个为默认单元
/// - APP_SYSTEM_LOG_DEFAULT_LINES: 单次查询默认返回行数
/// - APP_SYSTEM_LOG_MAX_LINES: 单次查询最大返回行数
/// - APP_SYSTEM_LOG_MAX_MESSAGE_BYTES: 单条日志正文最大字节数
/// - APP_SYSTEM_LOG_TIMEOUT_SECONDS: 单次查询超时（秒）
#[derive(Debug, Clone, Deserialize)]
pub struct SystemLogConfig {
    /// 可查看的 systemd 单元白名单，第一个为默认单元；为空表示关闭该功能
    #[serde(default)]
    pub units: Vec<String>,

    /// 单次查询默认返回行数
    #[serde(default = "default_lines")]
    pub default_lines: u32,

    /// 单次查询最大返回行数
    #[serde(default = "default_max_lines")]
    pub max_lines: u32,

    /// 单条日志正文最大字节数，超出截断
    #[serde(default = "default_max_message_bytes")]
    pub max_message_bytes: usize,

    /// 单次查询超时（秒）
    #[serde(default = "default_timeout_seconds")]
    pub timeout_seconds: u64,
}

impl Default for SystemLogConfig {
    fn default() -> Self {
        Self {
            units: Vec::new(),
            default_lines: default_lines(),
            max_lines: default_max_lines(),
            max_message_bytes: default_max_message_bytes(),
            timeout_seconds: default_timeout_seconds(),
        }
    }
}

fn default_lines() -> u32 {
    200
}

fn default_max_lines() -> u32 {
    1000
}

fn default_max_message_bytes() -> usize {
    4 * 1024
}

fn default_timeout_seconds() -> u64 {
    15
}
