use serde::Deserialize;

use super::{
    CorsConfig, DatabaseConfig, DatabasesInstancesConfig, JwtConfig, MongoConfig,
    MongoInstancesConfig, RedisConfig, RegistrationConfig, S3Config, S3InstancesConfig,
    ServerConfig, SiteConfig, SystemLogConfig, VerificationConfig,
};

/// 应用程序配置结构
///
/// 这是应用程序的主配置结构，包含了所有子系统的配置信息
///
/// ## 配置加载优先级
/// 1. **环境变量**（最高优先级）
/// 2. **配置文件**（中等优先级）
/// 3. **默认值**（最低优先级）
///
/// ## 环境变量命名规范
/// - 使用 `APP_` 前缀
/// - 嵌套配置用下划线分隔，如：`APP_DATABASE_URL`
/// - 数组配置用索引，如：`APP_REDIS_INSTANCES_0_NAME`
///
/// ## 配置的加载和初始化过程
/// 1. 首先从配置文件（如 application.yaml）中加载整体配置
/// 2. 然后从环境变量中读取配置并覆盖文件配置
/// 3. 最后通过 `init_from_file_with_env` 函数将配置注入到全局状态中
///    ```rust,no_run
///    use server_global::global;
///    use server_config::{Config, DatabaseConfig, ServerConfig, JwtConfig, RedisConfig};
///
///    async fn init_config_example(config: Config) {
///        // 注入主配置
///        global::init_config::<Config>(config.clone()).await;
///
///        // 注入数据库配置（root/admin/customer/guest 四类角色连接）
///        global::init_config::<DatabaseConfig>(config.root_database).await;
///        global::init_config::<DatabaseConfig>(config.admin_database).await;
///        global::init_config::<DatabaseConfig>(config.customer_database).await;
///        global::init_config::<DatabaseConfig>(config.guest_database).await;
///
///        // 注入服务器配置
///        global::init_config::<ServerConfig>(config.server).await;
///
///        // 注入 JWT 配置
///        global::init_config::<JwtConfig>(config.jwt).await;
///
///        // 注入 Redis 配置（如果存在）
///        if let Some(redis_config) = config.redis {
///            global::init_config::<RedisConfig>(redis_config).await;
///        }
///    }
///    ```
///
/// # 配置项说明
///
/// - `admin_database`: Admin 角色数据库配置，用于后台管理系统
/// - `customer_database`: Customer 角色数据库配置，用于普通用户业务操作
/// - `guest_database`: Guest 角色数据库配置，用于访客/匿名用户
/// - `database_instances`: 可选的数据库连接池配置，用于配置多个命名的数据库连接
/// - `server`: HTTP 服务器配置，包含监听地址和端口等
/// - `jwt`: JWT 认证配置，包含密钥和过期时间等
/// - `redis`: 主 Redis 配置，用于配置默认的 Redis 连接
/// - `mongo`: 主 MongoDB 配置，用于配置默认的 MongoDB 连接
/// - `mongo_instances`: 可选的 MongoDB 连接池配置，用于配置多个命名的 MongoDB 连接
///
/// # 示例配置（YAML）
/// ```yaml
/// admin_database:
///   url: "postgres://admin_user:pass@localhost:5432/dbname"
///   max_connections: 20
///
/// customer_database:
///   url: "postgres://customer_user:pass@localhost:5432/dbname"
///   max_connections: 100
///
/// guest_database:
///   url: "postgres://guest_user:pass@localhost:5432/dbname"
///   max_connections: 50
///
/// database_instances:
///   - name: "other_db"
///     url: "postgres://user:pass@localhost:5432/other_db"
///
/// server:
///   host: "127.0.0.1"
///   port: 8080
///
/// jwt:
///   secret: "your-secret-key"
///   expire: 3600
///
/// redis:
///   url: "redis://:password@localhost:6379/0"
/// ```
#[derive(Deserialize, Debug, Clone)]
pub struct Config {
    /// Root 角色数据库配置
    /// 用于迁移脚本
    pub root_database: DatabaseConfig,

    /// Admin 角色数据库配置
    /// 用于后台管理系统，拥有业务全表读写权限
    pub admin_database: DatabaseConfig,

    /// Customer 角色数据库配置
    /// 用于普通用户业务操作，仅可操作自身数据
    pub customer_database: DatabaseConfig,

    /// Guest 角色数据库配置
    /// 用于访客/匿名用户，仅可访问公开数据
    pub guest_database: DatabaseConfig,

    /// 可选的数据库连接池配置
    /// 用于配置多个命名的数据库连接
    pub database_instances: Option<Vec<DatabasesInstancesConfig>>,

    /// HTTP 服务器配置
    pub server: ServerConfig,

    /// 跨域配置；release 构建必须配置，debug 构建缺省时允许任意来源
    pub cors: Option<CorsConfig>,

    /// 站点配置（主域地址与事务性邮件开关）；缺省表示不生成站外链接、不发结果邮件
    pub site: Option<SiteConfig>,

    /// 前台用户注册策略；缺省表示不限制邮箱后缀
    pub registration: Option<RegistrationConfig>,

    /// JWT 认证配置
    pub jwt: JwtConfig,

    /// 主 Redis 配置
    pub redis: Option<RedisConfig>,

    /// 主 MongoDB 配置
    pub mongo: Option<MongoConfig>,

    /// 可选的 MongoDB 连接池配置
    /// 用于配置多个命名的 MongoDB 连接
    pub mongo_instances: Option<Vec<MongoInstancesConfig>>,

    /// 主 S3 配置
    pub s3: Option<S3Config>,

    /// 可选的 S3 连接池配置
    /// 用于配置多个命名的 S3 连接
    pub s3_instances: Option<Vec<S3InstancesConfig>>,

    /// 验证码配置
    pub verification: Option<VerificationConfig>,

    /// 系统日志（journalctl）配置；缺省表示未开启后台查看系统日志
    pub system_log: Option<SystemLogConfig>,
}
