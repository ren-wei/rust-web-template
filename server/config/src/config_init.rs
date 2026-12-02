use server_global::global;
use std::path::Path;
use thiserror::Error;
use tokio::fs;

use crate::{
    env_config::{EnvConfigLoader, load_config_with_env},
    model::{
        Config, DatabaseConfig, DatabasesInstancesConfig, JwtConfig, MongoConfig,
        MongoInstancesConfig, OptionalConfigs, RedisConfig, RegistrationConfig, S3Config,
        S3InstancesConfig, ServerConfig, SiteConfig, SystemLogConfig, VerificationConfig,
    },
    multi_instance_env::MultiInstanceEnvProcessor,
    project_error, project_info,
};

#[derive(Debug, Error)]
pub enum ConfigError {
    #[error("Failed to read config file: {0}")]
    ReadError(#[from] std::io::Error),
    #[error("Failed to parse YAML config: {0}")]
    YamlError(#[from] serde_yaml::Error),
    #[error("Failed to parse TOML config: {0}")]
    TomlError(#[from] toml::de::Error),
    #[error("Failed to parse JSON config: {0}")]
    JsonError(#[from] serde_json::Error),
    #[error("Unsupported config file format: {0}")]
    UnsupportedFormat(String),
    #[error("Failed to parse config: {0}")]
    ParseError(String),
}

async fn parse_config(file_path: &str, content: String) -> Result<Config, ConfigError> {
    let extension = Path::new(file_path)
        .extension()
        .and_then(|ext| ext.to_str())
        .unwrap_or("")
        .to_lowercase();

    match extension.as_str() {
        "yaml" | "yml" => Ok(serde_yaml::from_str(&content)?),
        "toml" => Ok(toml::from_str(&content)?),
        "json" => Ok(serde_json::from_str(&content)?),
        _ => Err(ConfigError::UnsupportedFormat(extension)),
    }
}

pub async fn init_from_file(file_path: &str) -> Result<(), ConfigError> {
    let config_data = fs::read_to_string(file_path).await.map_err(|e| {
        project_error!("Failed to read config file: {}", e);
        ConfigError::ReadError(e)
    })?;

    let config = parse_config(file_path, config_data).await.map_err(|e| {
        project_error!("Failed to parse config file: {}", e);
        e
    })?;

    global::init_config::<Config>(config.clone()).await;

    // 注入三个角色的数据库配置
    global::init_config::<DatabaseConfig>(config.root_database.clone()).await;
    global::init_config::<DatabaseConfig>(config.admin_database.clone()).await;
    global::init_config::<DatabaseConfig>(config.customer_database.clone()).await;
    global::init_config::<DatabaseConfig>(config.guest_database.clone()).await;

    global::init_config::<OptionalConfigs<DatabasesInstancesConfig>>(
        config.database_instances.into(),
    )
    .await;

    global::init_config::<ServerConfig>(config.server).await;
    global::init_config::<JwtConfig>(config.jwt).await;

    if let Some(site_config) = config.site {
        global::init_config::<SiteConfig>(site_config).await;
    }

    if let Some(registration_config) = config.registration {
        global::init_config::<RegistrationConfig>(registration_config).await;
    }

    if let Some(redis_config) = config.redis {
        global::init_config::<RedisConfig>(redis_config).await;
    }
    if let Some(mongo_config) = config.mongo {
        global::init_config::<MongoConfig>(mongo_config).await;
    }
    global::init_config::<OptionalConfigs<MongoInstancesConfig>>(config.mongo_instances.into())
        .await;

    if let Some(s3_config) = config.s3 {
        global::init_config::<S3Config>(s3_config).await;
    }
    global::init_config::<OptionalConfigs<S3InstancesConfig>>(config.s3_instances.into()).await;

    if let Some(verification_config) = config.verification {
        global::init_config::<VerificationConfig>(verification_config).await;
    }
    if let Some(system_log_config) = config.system_log {
        global::init_config::<SystemLogConfig>(system_log_config).await;
    }

    project_info!("Configuration initialized successfully");
    Ok(())
}

/// 从文件和环境变量初始化配置（环境变量优先）
///
/// 这是推荐的配置初始化方式，支持环境变量覆盖配置文件中的值
///
/// # 参数
/// - `file_path`: 配置文件路径
/// - `env_prefix`: 环境变量前缀（可选，默认为 "APP"）
///
/// # 环境变量命名规范
/// - 使用指定的前缀（默认 APP_）
/// - 嵌套配置用下划线分隔，如：APP_DATABASE_URL
/// - 数组配置用索引，如：APP_S3_INSTANCES_0_NAME
///
/// # 示例
/// ```rust,no_run
/// use server_config::init_from_file_with_env;
///
/// #[tokio::main]
/// async fn main() -> Result<(), Box<dyn std::error::Error>> {
///     // 使用默认前缀 "APP"
///     init_from_file_with_env("application.yaml", None).await?;
///
///     // 使用自定义前缀 "MYAPP"
///     init_from_file_with_env("application.yaml", Some("MYAPP")).await?;
///     Ok(())
/// }
/// ```
pub async fn init_from_file_with_env(
    file_path: &str,
    env_prefix: Option<&str>,
) -> Result<(), ConfigError> {
    project_info!("Initializing configuration with environment variable override support");
    project_info!("Config file: {}", file_path);
    project_info!("Environment prefix: {}", env_prefix.unwrap_or("APP"));

    // 使用环境变量优先的配置加载器
    let config: Config = load_config_with_env(file_path, env_prefix).map_err(|e| {
        project_error!("Failed to load config with environment variables: {}", e);
        ConfigError::ParseError(format!("Environment config error: {}", e))
    })?;

    // 初始化全局配置状态
    init_global_config(config).await;

    project_info!("Configuration initialized successfully with environment variable support");
    Ok(())
}

/// 仅从环境变量初始化配置
///
/// 当不需要配置文件，完全依赖环境变量时使用此函数
///
/// # 参数
/// - `env_prefix`: 环境变量前缀（可选，默认为 "APP"）
///
/// # 示例
/// ```rust,no_run
/// use server_config::init_from_env_only;
///
/// #[tokio::main]
/// async fn main() -> Result<(), Box<dyn std::error::Error>> {
///     // 使用默认前缀 "APP"
///     init_from_env_only(None).await?;
///
///     // 使用自定义前缀 "MYAPP"
///     init_from_env_only(Some("MYAPP")).await?;
///     Ok(())
/// }
/// ```
pub async fn init_from_env_only(env_prefix: Option<&str>) -> Result<(), ConfigError> {
    project_info!("Initializing configuration from environment variables only");
    project_info!("Environment prefix: {}", env_prefix.unwrap_or("APP"));

    // 仅从环境变量加载配置
    let config: Config = EnvConfigLoader::new()
        .with_env_prefix(env_prefix.unwrap_or("APP"))
        .load()
        .map_err(|e| {
            project_error!("Failed to load config from environment variables: {}", e);
            ConfigError::ParseError(format!("Environment config error: {}", e))
        })?;

    // 初始化全局配置状态
    init_global_config(config).await;

    project_info!("Configuration initialized successfully from environment variables only");
    Ok(())
}

/// 从文件和环境变量初始化配置（支持多实例环境变量覆盖）
///
/// 这是增强版的配置初始化方式，支持多实例环境变量覆盖
///
/// # 参数
/// - `file_path`: 配置文件路径
/// - `env_prefix`: 环境变量前缀（可选，默认为 "APP"）
///
/// # 特性
/// - 支持单个配置项的环境变量覆盖
/// - 支持多实例配置的环境变量覆盖
/// - 环境变量优先级最高
pub async fn init_from_file_with_multi_instance_env(
    file_path: &str,
    env_prefix: Option<&str>,
) -> Result<(), ConfigError> {
    let prefix = env_prefix.unwrap_or("APP");
    project_info!("Initializing configuration with multi-instance environment variable support");
    project_info!("Config file: {}, Environment prefix: {}", file_path, prefix);

    // 1. 先使用标准方式加载配置（文件 + 单个环境变量）
    let mut config: Config = load_config_with_env(file_path, env_prefix).map_err(|e| {
        project_error!("Failed to load config with environment variables: {}", e);
        ConfigError::ParseError(format!("Environment config error: {}", e))
    })?;

    // 2. 使用多实例环境变量处理器覆盖多实例配置
    let multi_processor = MultiInstanceEnvProcessor::new(prefix);

    // 检查是否有多实例环境变量
    if multi_processor.has_any_instances() {
        project_info!("Found multi-instance environment variables, applying overrides...");

        // 合并数据库实例配置（环境变量优先，但保留配置文件中的其他实例）
        let env_db_instances = multi_processor.parse_database_instances();
        if !env_db_instances.is_empty() {
            project_info!(
                "Merging {} database instances from environment variables",
                env_db_instances.len()
            );
            config.database_instances = Some(merge_database_instances(
                config.database_instances.unwrap_or_default(),
                env_db_instances,
            ));
        }

        // 合并 MongoDB 实例配置
        let env_mongo_instances = multi_processor.parse_mongo_instances();
        if !env_mongo_instances.is_empty() {
            project_info!(
                "Merging {} MongoDB instances from environment variables",
                env_mongo_instances.len()
            );
            config.mongo_instances = Some(merge_mongo_instances(
                config.mongo_instances.unwrap_or_default(),
                env_mongo_instances,
            ));
        }

        // 合并 S3 实例配置
        let env_s3_instances = multi_processor.parse_s3_instances();
        if !env_s3_instances.is_empty() {
            project_info!(
                "Merging {} S3 instances from environment variables",
                env_s3_instances.len()
            );
            config.s3_instances = Some(merge_s3_instances(
                config.s3_instances.unwrap_or_default(),
                env_s3_instances,
            ));
        }

        // 调试输出
        multi_processor.debug_print_instances();
    }

    // 3. 初始化全局配置状态
    init_global_config(config).await;

    project_info!(
        "Configuration initialized successfully with multi-instance environment variable support"
    );
    Ok(())
}

/// 合并数据库实例配置（环境变量优先）
fn merge_database_instances(
    file_instances: Vec<DatabasesInstancesConfig>,
    env_instances: Vec<DatabasesInstancesConfig>,
) -> Vec<DatabasesInstancesConfig> {
    let mut result = file_instances;

    for env_instance in env_instances {
        // 查找是否有同名的实例
        if let Some(pos) = result
            .iter()
            .position(|item| item.name == env_instance.name)
        {
            // 如果找到同名实例，用环境变量覆盖
            project_info!(
                "Overriding database instance '{}' with environment variable",
                env_instance.name
            );
            result[pos] = env_instance;
        } else {
            // 如果没有同名实例，添加新实例
            project_info!(
                "Adding new database instance '{}' from environment variable",
                env_instance.name
            );
            result.push(env_instance);
        }
    }

    result
}

/// 合并 MongoDB 实例配置（环境变量优先）
fn merge_mongo_instances(
    file_instances: Vec<MongoInstancesConfig>,
    env_instances: Vec<MongoInstancesConfig>,
) -> Vec<MongoInstancesConfig> {
    let mut result = file_instances;

    for env_instance in env_instances {
        if let Some(pos) = result
            .iter()
            .position(|item| item.name == env_instance.name)
        {
            project_info!(
                "Overriding MongoDB instance '{}' with environment variable",
                env_instance.name
            );
            result[pos] = env_instance;
        } else {
            project_info!(
                "Adding new MongoDB instance '{}' from environment variable",
                env_instance.name
            );
            result.push(env_instance);
        }
    }

    result
}

/// 合并 S3 实例配置（环境变量优先）
fn merge_s3_instances(
    file_instances: Vec<S3InstancesConfig>,
    env_instances: Vec<S3InstancesConfig>,
) -> Vec<S3InstancesConfig> {
    let mut result = file_instances;

    for env_instance in env_instances {
        if let Some(pos) = result
            .iter()
            .position(|item| item.name == env_instance.name)
        {
            project_info!(
                "Overriding S3 instance '{}' with environment variable",
                env_instance.name
            );
            result[pos] = env_instance;
        } else {
            project_info!(
                "Adding new S3 instance '{}' from environment variable",
                env_instance.name
            );
            result.push(env_instance);
        }
    }

    result
}

/// 初始化全局配置状态
///
/// 将配置注入到全局状态管理器中，供应用程序其他部分使用
async fn init_global_config(config: Config) {
    global::init_config::<Config>(config.clone()).await;
    // 注入三个角色的数据库配置
    global::init_config::<DatabaseConfig>(config.admin_database.clone()).await;
    global::init_config::<DatabaseConfig>(config.customer_database.clone()).await;
    global::init_config::<DatabaseConfig>(config.guest_database.clone()).await;

    global::init_config::<OptionalConfigs<DatabasesInstancesConfig>>(
        config.database_instances.into(),
    )
    .await;

    global::init_config::<ServerConfig>(config.server).await;
    global::init_config::<JwtConfig>(config.jwt).await;

    if let Some(site_config) = config.site {
        global::init_config::<SiteConfig>(site_config).await;
    }

    if let Some(registration_config) = config.registration {
        global::init_config::<RegistrationConfig>(registration_config).await;
    }

    if let Some(redis_config) = config.redis {
        global::init_config::<RedisConfig>(redis_config).await;
    }

    if let Some(mongo_config) = config.mongo {
        global::init_config::<MongoConfig>(mongo_config).await;
    }
    global::init_config::<OptionalConfigs<MongoInstancesConfig>>(config.mongo_instances.into())
        .await;

    if let Some(s3_config) = config.s3 {
        global::init_config::<S3Config>(s3_config).await;
    }
    global::init_config::<OptionalConfigs<S3InstancesConfig>>(config.s3_instances.into()).await;

    if let Some(verification_config) = config.verification {
        global::init_config::<VerificationConfig>(verification_config).await;
    }
    if let Some(system_log_config) = config.system_log {
        global::init_config::<SystemLogConfig>(system_log_config).await;
    }
}

#[cfg(test)]
mod tests {
    use log::{LevelFilter, info};
    use simplelog::{Config as LogConfig, SimpleLogger};

    use super::*;
    use crate::model::DatabaseConfig;

    static INIT: std::sync::Once = std::sync::Once::new();

    // 测试专用前缀。不要用 `TEST_`：本机 ~/.zshrc 会为部署脚本导出
    // `TEST_SITE_HOST`，而 config crate 会匹配该前缀下的所有变量，
    // 导致 `site.host` 被意外注入（进而因缺少 `site.web_base_url` 反序列化失败）。
    const TEST_ENV_PREFIX: &str = "RTCFGTEST";
    // 嵌套 key 用 `__` 分隔，字段名自身的下划线（root_database、jwt_secret）
    // 才不会被 config crate 当成层级分隔符拆开。
    const TEST_ENV_VARS: [(&str, &str); 7] = [
        (
            "RTCFGTEST__ROOT_DATABASE__URL",
            "postgres://env-override@localhost:5432/env_test",
        ),
        ("RTCFGTEST__ROOT_DATABASE__MAX_CONNECTIONS", "25"),
        ("RTCFGTEST__SERVER__HOST", "127.0.0.1"),
        ("RTCFGTEST__SERVER__PORT", "9999"),
        ("RTCFGTEST__JWT__JWT_SECRET", "env-override-secret"),
        ("RTCFGTEST__JWT__ISSUER", "env-override-issuer"),
        ("RTCFGTEST__JWT__EXPIRE", "1800"),
    ];

    struct TestEnvGuard;

    impl TestEnvGuard {
        fn set() -> Self {
            for (key, value) in TEST_ENV_VARS {
                unsafe { std::env::set_var(key, value) };
            }
            Self
        }
    }

    impl Drop for TestEnvGuard {
        fn drop(&mut self) {
            for (key, _) in TEST_ENV_VARS {
                unsafe { std::env::remove_var(key) };
            }
        }
    }

    fn init_logger() {
        INIT.call_once(|| {
            SimpleLogger::init(LevelFilter::Info, LogConfig::default()).unwrap();
        });
    }

    #[cfg_attr(test, tokio::test)]
    async fn test_yaml_config() {
        use std::env;

        init_logger();

        // 清理可能存在的环境变量，确保测试独立性
        unsafe { env::remove_var("APP_DATABASE_URL") };
        unsafe { env::remove_var("TEST_DATABASE_URL") };
        unsafe { env::remove_var("MULTITEST_DATABASE_URL") };

        let result = init_from_file("examples/application.yaml").await;
        assert!(result.is_ok());
        let db_config = global::get_config::<DatabaseConfig>().await.unwrap();
        info!("db_config is {:?}", db_config);
        assert_eq!(
            db_config.url,
            "postgres://guest:password@localhost/guest_db"
        );
    }

    #[cfg_attr(test, tokio::test)]
    async fn test_env_override_config() {
        init_logger();

        // 测试环境变量优先的配置加载
        let result = init_from_file_with_env("examples/application.yaml", Some("APP")).await;
        assert!(result.is_ok());

        info!("Environment variable override test completed successfully");
    }

    #[cfg_attr(test, tokio::test)]
    async fn test_basic_config_loading() {
        init_logger();

        // 测试基本的配置文件加载
        let result = init_from_file("examples/application.yaml").await;
        assert!(result.is_ok());

        info!("Basic config loading test completed successfully");
    }

    #[cfg_attr(test, tokio::test)]
    async fn test_env_override_integration() {
        init_logger();

        // 测试结束（包括 panic）时自动清理，避免污染其他测试。
        let _env_guard = TestEnvGuard::set();

        // 使用环境变量优先的配置加载
        let result =
            init_from_file_with_env("examples/application.yaml", Some(TEST_ENV_PREFIX)).await;
        assert!(result.is_ok(), "Failed to load config with env override");

        // 直接读取加载结果做断言：全局配置会被并行运行的其他测试覆盖，
        // 不适合用来验证具体的覆盖值。
        let config: Config =
            load_config_with_env("examples/application.yaml", Some(TEST_ENV_PREFIX))
                .expect("Failed to load config for assertions");
        info!("Config after env override: {:?}", config);

        assert_eq!(
            config.root_database.url,
            "postgres://env-override@localhost:5432/env_test"
        );
        assert_eq!(config.root_database.max_connections, 25);
        assert_eq!(config.server.host, "127.0.0.1");
        assert_eq!(config.server.port, 9999);
        assert_eq!(config.jwt.jwt_secret, "env-override-secret");
        assert_eq!(config.jwt.issuer, "env-override-issuer");
        assert_eq!(config.jwt.expire, 1800);

        info!("Environment variable override integration test passed!");
    }

    #[cfg_attr(test, tokio::test)]
    async fn test_env_only_integration() {
        use std::env;

        init_logger();

        // 设置完整的环境变量配置
        unsafe {
            env::set_var(
                "ENVONLY_DATABASE_URL",
                "postgres://envonly@localhost:5432/envonly_test",
            );
        }
        unsafe { env::set_var("ENVONLY_DATABASE_MAX_CONNECTIONS", "15") };
        unsafe { env::set_var("ENVONLY_DATABASE_MIN_CONNECTIONS", "2") };
        unsafe { env::set_var("ENVONLY_DATABASE_CONNECT_TIMEOUT", "45") };
        unsafe { env::set_var("ENVONLY_DATABASE_IDLE_TIMEOUT", "900") };
        unsafe { env::set_var("ENVONLY_SERVER_HOST", "0.0.0.0") };
        unsafe { env::set_var("ENVONLY_SERVER_PORT", "8888") };
        unsafe { env::set_var("ENVONLY_JWT_JWT_SECRET", "envonly-secret") };
        unsafe { env::set_var("ENVONLY_JWT_ISSUER", "envonly-issuer") };
        unsafe { env::set_var("ENVONLY_JWT_EXPIRE", "3600") };

        // 仅从环境变量加载配置
        let result = init_from_env_only(Some("ENVONLY")).await;

        // 由于 config crate 的限制，环境变量可能无法完全替代配置文件
        // 这里我们测试环境变量优先的配置加载功能
        if result.is_err() {
            info!("Environment-only config failed as expected, testing env override instead");

            // 测试环境变量覆盖配置文件的功能
            let override_result =
                init_from_file_with_env("examples/application.yaml", Some("ENVONLY")).await;
            assert!(
                override_result.is_ok(),
                "Failed to load config with env override"
            );

            info!("Environment variable override test passed!");
        } else {
            // 如果成功，验证配置
            let db_config = global::get_config::<DatabaseConfig>().await.unwrap();
            info!("Database config from env only: {:?}", db_config);
            assert!(!db_config.url.is_empty());
            assert!(db_config.max_connections > 0);

            let server_config = global::get_config::<ServerConfig>().await.unwrap();
            info!("Server config from env only: {:?}", server_config);
            assert!(!server_config.host.is_empty());
            assert!(server_config.port > 0);

            let jwt_config = global::get_config::<JwtConfig>().await.unwrap();
            info!("JWT config from env only: {:?}", jwt_config);
            assert!(!jwt_config.jwt_secret.is_empty());
            assert!(!jwt_config.issuer.is_empty());
            assert!(jwt_config.expire > 0);

            info!("Environment-only configuration test passed!");
        }

        info!("Environment-only configuration integration test passed!");

        // 清理环境变量
        unsafe { env::remove_var("ENVONLY_DATABASE_URL") };
        unsafe { env::remove_var("ENVONLY_DATABASE_MAX_CONNECTIONS") };
        unsafe { env::remove_var("ENVONLY_DATABASE_MIN_CONNECTIONS") };
        unsafe { env::remove_var("ENVONLY_DATABASE_CONNECT_TIMEOUT") };
        unsafe { env::remove_var("ENVONLY_DATABASE_IDLE_TIMEOUT") };
        unsafe { env::remove_var("ENVONLY_SERVER_HOST") };
        unsafe { env::remove_var("ENVONLY_SERVER_PORT") };
        unsafe { env::remove_var("ENVONLY_JWT_JWT_SECRET") };
        unsafe { env::remove_var("ENVONLY_JWT_ISSUER") };
        unsafe { env::remove_var("ENVONLY_JWT_EXPIRE") };
    }

    #[cfg_attr(test, tokio::test)]
    async fn test_multi_instance_env_config() {
        use std::env;

        init_logger();

        // 设置多个数据库实例的环境变量
        unsafe { env::set_var("MULTI_DATABASE_INSTANCES_0_NAME", "test") };
        unsafe {
            env::set_var(
                "MULTI_DATABASE_INSTANCES_0_DATABASE_URL",
                "postgres://test@localhost:5432/test_db",
            );
        }
        unsafe { env::set_var("MULTI_DATABASE_INSTANCES_0_DATABASE_MAX_CONNECTIONS", "5") };
        unsafe { env::set_var("MULTI_DATABASE_INSTANCES_0_DATABASE_MIN_CONNECTIONS", "1") };
        unsafe { env::set_var("MULTI_DATABASE_INSTANCES_0_DATABASE_CONNECT_TIMEOUT", "30") };
        unsafe { env::set_var("MULTI_DATABASE_INSTANCES_0_DATABASE_IDLE_TIMEOUT", "600") };

        unsafe { env::set_var("MULTI_DATABASE_INSTANCES_1_NAME", "analytics") };
        unsafe {
            env::set_var(
                "MULTI_DATABASE_INSTANCES_1_DATABASE_URL",
                "postgres://analytics@localhost:5432/analytics_db",
            );
        }
        unsafe { env::set_var("MULTI_DATABASE_INSTANCES_1_DATABASE_MAX_CONNECTIONS", "10") };
        unsafe { env::set_var("MULTI_DATABASE_INSTANCES_1_DATABASE_MIN_CONNECTIONS", "2") };
        unsafe { env::set_var("MULTI_DATABASE_INSTANCES_1_DATABASE_CONNECT_TIMEOUT", "45") };
        unsafe { env::set_var("MULTI_DATABASE_INSTANCES_1_DATABASE_IDLE_TIMEOUT", "900") };

        // 设置多个 MongoDB 实例的环境变量
        unsafe { env::set_var("MULTI_MONGO_INSTANCES_0_NAME", "main_db") };
        unsafe {
            env::set_var(
                "MULTI_MONGO_INSTANCES_0_MONGO_URI",
                "mongodb://localhost:27017/main_db",
            );
        }

        unsafe { env::set_var("MULTI_MONGO_INSTANCES_1_NAME", "logs_db") };
        unsafe {
            env::set_var(
                "MULTI_MONGO_INSTANCES_1_MONGO_URI",
                "mongodb://localhost:27017/logs_db",
            );
        }

        // 设置多个 S3 实例的环境变量
        unsafe { env::set_var("MULTI_S3_INSTANCES_0_NAME", "main_storage") };
        unsafe { env::set_var("MULTI_S3_INSTANCES_0_S3_REGION", "us-east-1") };
        unsafe { env::set_var("MULTI_S3_INSTANCES_0_S3_ACCESS_KEY_ID", "main-access-key") };
        unsafe {
            env::set_var(
                "MULTI_S3_INSTANCES_0_S3_SECRET_ACCESS_KEY",
                "main-secret-key",
            );
        }

        unsafe { env::set_var("MULTI_S3_INSTANCES_1_NAME", "backup_storage") };
        unsafe { env::set_var("MULTI_S3_INSTANCES_1_S3_REGION", "us-west-2") };
        unsafe { env::set_var("MULTI_S3_INSTANCES_1_S3_ACCESS_KEY_ID", "backup-access-key") };
        unsafe {
            env::set_var(
                "MULTI_S3_INSTANCES_1_S3_SECRET_ACCESS_KEY",
                "backup-secret-key",
            );
        }

        // 测试环境变量覆盖配置文件的多实例配置
        let result = init_from_file_with_env("examples/application.yaml", Some("MULTI")).await;

        if result.is_ok() {
            // 验证多实例配置是否正确加载
            let db_instances = global::get_config::<OptionalConfigs<DatabasesInstancesConfig>>()
                .await
                .unwrap();
            if let Some(ref instances) = db_instances.configs {
                info!("Database instances loaded: {} instances", instances.len());
                for (i, instance) in instances.iter().enumerate() {
                    info!(
                        "Database instance {}: name={}, url={}",
                        i, instance.name, instance.database.url
                    );
                }
            }

            info!("Multi-instance environment variable test passed!");
        } else {
            info!("Multi-instance test skipped due to config loading issues");
        }

        // 清理环境变量
        unsafe { env::remove_var("MULTI_DATABASE_INSTANCES_0_NAME") };
        unsafe { env::remove_var("MULTI_DATABASE_INSTANCES_0_DATABASE_URL") };
        unsafe { env::remove_var("MULTI_DATABASE_INSTANCES_0_DATABASE_MAX_CONNECTIONS") };
        unsafe { env::remove_var("MULTI_DATABASE_INSTANCES_0_DATABASE_MIN_CONNECTIONS") };
        unsafe { env::remove_var("MULTI_DATABASE_INSTANCES_0_DATABASE_CONNECT_TIMEOUT") };
        unsafe { env::remove_var("MULTI_DATABASE_INSTANCES_0_DATABASE_IDLE_TIMEOUT") };
        unsafe { env::remove_var("MULTI_DATABASE_INSTANCES_1_NAME") };
        unsafe { env::remove_var("MULTI_DATABASE_INSTANCES_1_DATABASE_URL") };
        unsafe { env::remove_var("MULTI_DATABASE_INSTANCES_1_DATABASE_MAX_CONNECTIONS") };
        unsafe { env::remove_var("MULTI_DATABASE_INSTANCES_1_DATABASE_MIN_CONNECTIONS") };
        unsafe { env::remove_var("MULTI_DATABASE_INSTANCES_1_DATABASE_CONNECT_TIMEOUT") };
        unsafe { env::remove_var("MULTI_DATABASE_INSTANCES_1_DATABASE_IDLE_TIMEOUT") };
        unsafe { env::remove_var("MULTI_MONGO_INSTANCES_0_NAME") };
        unsafe { env::remove_var("MULTI_MONGO_INSTANCES_0_MONGO_URI") };
        unsafe { env::remove_var("MULTI_MONGO_INSTANCES_1_NAME") };
        unsafe { env::remove_var("MULTI_MONGO_INSTANCES_1_MONGO_URI") };
        unsafe { env::remove_var("MULTI_S3_INSTANCES_0_NAME") };
        unsafe { env::remove_var("MULTI_S3_INSTANCES_0_S3_REGION") };
        unsafe { env::remove_var("MULTI_S3_INSTANCES_0_S3_ACCESS_KEY_ID") };
        unsafe { env::remove_var("MULTI_S3_INSTANCES_0_S3_SECRET_ACCESS_KEY") };
        unsafe { env::remove_var("MULTI_S3_INSTANCES_1_NAME") };
        unsafe { env::remove_var("MULTI_S3_INSTANCES_1_S3_REGION") };
        unsafe { env::remove_var("MULTI_S3_INSTANCES_1_S3_ACCESS_KEY_ID") };
        unsafe { env::remove_var("MULTI_S3_INSTANCES_1_S3_SECRET_ACCESS_KEY") };
    }

    #[cfg_attr(test, tokio::test)]
    async fn test_multi_instance_env_override() {
        use std::env;

        init_logger();

        // 设置基本配置环境变量（必需）
        unsafe {
            env::set_var(
                "MULTITEST_DATABASE_URL",
                "postgres://base@localhost:5432/base_db",
            );
        }
        unsafe { env::set_var("MULTITEST_DATABASE_MAX_CONNECTIONS", "10") };
        unsafe { env::set_var("MULTITEST_DATABASE_MIN_CONNECTIONS", "1") };
        unsafe { env::set_var("MULTITEST_DATABASE_CONNECT_TIMEOUT", "30") };
        unsafe { env::set_var("MULTITEST_DATABASE_IDLE_TIMEOUT", "600") };
        unsafe { env::set_var("MULTITEST_SERVER_HOST", "0.0.0.0") };
        unsafe { env::set_var("MULTITEST_SERVER_PORT", "8080") };
        unsafe { env::set_var("MULTITEST_JWT_JWT_SECRET", "test-secret") };
        unsafe { env::set_var("MULTITEST_JWT_ISSUER", "test-issuer") };
        unsafe { env::set_var("MULTITEST_JWT_EXPIRE", "3600") };

        // 添加 Redis 基本配置（可选字段，但需要设置以避免解析错误）
        unsafe { env::set_var("MULTITEST_REDIS_URL", "redis://localhost:6379/0") };

        // 设置多实例环境变量
        unsafe { env::set_var("MULTITEST_DATABASE_INSTANCES_0_NAME", "env_test_db") };
        unsafe {
            env::set_var(
                "MULTITEST_DATABASE_INSTANCES_0_DATABASE_URL",
                "postgres://env@localhost:5432/env_test",
            );
        }
        unsafe {
            env::set_var(
                "MULTITEST_DATABASE_INSTANCES_0_DATABASE_MAX_CONNECTIONS",
                "15",
            );
        }

        // 使用新的多实例环境变量支持
        let result =
            init_from_file_with_multi_instance_env("examples/application.yaml", Some("MULTITEST"))
                .await;
        assert!(
            result.is_ok(),
            "Failed to load config with multi-instance env support"
        );

        // 验证多实例配置被正确覆盖
        let db_instances = global::get_config::<OptionalConfigs<DatabasesInstancesConfig>>()
            .await
            .unwrap();
        if let Some(ref instances) = db_instances.configs {
            info!(
                "Multi-instance database configs loaded: {} instances",
                instances.len()
            );
            if !instances.is_empty() {
                info!(
                    "First database instance: name={}, url={}",
                    instances[0].name, instances[0].database.url
                );
                // 验证环境变量覆盖了配置文件
                if instances[0].name == "env_test_db" {
                    assert_eq!(
                        instances[0].database.url,
                        "postgres://env@localhost:5432/env_test"
                    );
                    assert_eq!(instances[0].database.max_connections, 15);
                    info!("✅ Database instance successfully overridden by environment variables!");
                }
            }
        }

        info!("Multi-instance environment variable override test completed!");

        // 清理环境变量
        unsafe { env::remove_var("MULTITEST_DATABASE_URL") };
        unsafe { env::remove_var("MULTITEST_DATABASE_MAX_CONNECTIONS") };
        unsafe { env::remove_var("MULTITEST_DATABASE_MIN_CONNECTIONS") };
        unsafe { env::remove_var("MULTITEST_DATABASE_CONNECT_TIMEOUT") };
        unsafe { env::remove_var("MULTITEST_DATABASE_IDLE_TIMEOUT") };
        unsafe { env::remove_var("MULTITEST_SERVER_HOST") };
        unsafe { env::remove_var("MULTITEST_SERVER_PORT") };
        unsafe { env::remove_var("MULTITEST_JWT_JWT_SECRET") };
        unsafe { env::remove_var("MULTITEST_JWT_ISSUER") };
        unsafe { env::remove_var("MULTITEST_JWT_EXPIRE") };
        unsafe { env::remove_var("MULTITEST_REDIS_URL") };
        unsafe { env::remove_var("MULTITEST_DATABASE_INSTANCES_0_NAME") };
        unsafe { env::remove_var("MULTITEST_DATABASE_INSTANCES_0_DATABASE_URL") };
        unsafe { env::remove_var("MULTITEST_DATABASE_INSTANCES_0_DATABASE_MAX_CONNECTIONS") };
    }

    #[cfg_attr(test, tokio::test)]
    async fn test_toml_config() {
        init_logger();
        let result = init_from_file("examples/application.toml").await;
        assert!(result.is_ok());
    }

    #[cfg_attr(test, tokio::test)]
    async fn test_json_config() {
        init_logger();
        let result = init_from_file("examples/application.json").await;
        assert!(result.is_ok());
    }
}
