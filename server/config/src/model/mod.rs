pub use config::Config;
pub use cors_config::CorsConfig;
pub use database_config::{DatabaseConfig, DatabasesInstancesConfig};
pub use jwt_config::JwtConfig;
pub use mongo_config::{MongoConfig, MongoInstancesConfig};
pub use redis_config::RedisConfig;
pub use registration_config::RegistrationConfig;
pub use s3_config::{CdnAuthConfig, S3Config, S3InstancesConfig};
pub use server_config::ServerConfig;
pub use site_config::SiteConfig;
pub use system_log_config::SystemLogConfig;
pub use verification_config::{AliyunSmsConfig, SmtpConfig, VerificationConfig};

/// 可选配置集合的包装类
#[allow(dead_code)]
#[derive(Debug, Clone)]
pub struct OptionalConfigs<T> {
    pub configs: Option<Vec<T>>,
}

impl<T> From<Option<Vec<T>>> for OptionalConfigs<T> {
    fn from(configs: Option<Vec<T>>) -> Self {
        Self { configs }
    }
}

mod config;
mod cors_config;
mod database_config;
mod jwt_config;
mod mongo_config;
mod redis_config;
mod registration_config;
mod s3_config;
mod server_config;
mod site_config;
mod system_log_config;
mod verification_config;
