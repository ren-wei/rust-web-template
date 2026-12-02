use serde::Deserialize;

/// Redis 配置
///
/// 支持的环境变量：
/// - APP_REDIS_URL: Redis 连接 URL
#[derive(Debug, Clone, Deserialize)]
pub struct RedisConfig {
    /// Redis 连接 URL
    /// 环境变量: APP_REDIS_URL
    ///
    /// 支持以下格式：
    /// 1. 标准 TCP 连接:
    ///    redis://[<username>][:<password>@]<hostname>[:port][/[<db>][?protocol=<protocol>]]
    ///    示例：
    ///    - 基本连接：redis://127.0.0.1:6379/0
    ///    - 带密码：redis://:password@127.0.0.1:6379/0
    ///    - 带用户名和密码：redis://username:password@127.0.0.1:6379/0
    ///
    /// 2. Unix Socket 连接 (如果系统支持):
    ///    redis+unix:///<path>[?db=<db>[&pass=<password>][&user=<username>][&protocol=<protocol>]]
    ///    或
    ///    unix:///<path>[?db=<db>][&pass=<password>][&user=<username>][&protocol=<protocol>]]
    pub url: String,
}
