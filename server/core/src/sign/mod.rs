mod api_key;
mod api_key_middleware;
mod memory_nonce_store;
mod nonce_store;
mod redis_nonce_store;

pub use api_key::{
    ApiKeyConfig, ComplexApiKeyValidator, SignatureAlgorithm, SimpleApiKeyValidator,
};
pub use api_key_middleware::{
    ApiKeySource, ApiKeyValidation, ComplexApiKeyConfig, SimpleApiKeyConfig, api_key_middleware,
    protect_route,
};
pub use memory_nonce_store::{MemoryNonceStore, create_memory_nonce_store_factory};
pub use nonce_store::{NonceStore, NonceStoreFactory};
pub use redis_nonce_store::{RedisNonceStore, create_redis_nonce_store_factory};

use once_cell::sync::Lazy;
use std::sync::Arc;
use tokio::sync::RwLock;

pub enum ValidatorType {
    Simple,
    Complex,
}

type ApiKeyValidators = (
    Arc<RwLock<SimpleApiKeyValidator>>,
    Arc<RwLock<ComplexApiKeyValidator>>,
);

static API_KEY_VALIDATORS: Lazy<ApiKeyValidators> = Lazy::new(|| {
    (
        Arc::new(RwLock::new(SimpleApiKeyValidator::new())),
        Arc::new(RwLock::new(ComplexApiKeyValidator::new(None))),
    )
});

pub async fn get_simple_validator() -> SimpleApiKeyValidator {
    API_KEY_VALIDATORS.0.read().await.clone()
}

pub async fn get_complex_validator() -> ComplexApiKeyValidator {
    API_KEY_VALIDATORS.1.read().await.clone()
}

pub async fn add_key(validator_type: ValidatorType, key: &str, secret: Option<&str>) {
    match validator_type {
        ValidatorType::Simple => {
            API_KEY_VALIDATORS.0.write().await.add_key(key.to_string());
        },
        ValidatorType::Complex => {
            if let Some(secret) = secret {
                API_KEY_VALIDATORS
                    .1
                    .write()
                    .await
                    .add_key_secret(key.to_string(), secret.to_string());
            }
        },
    }
}

pub async fn remove_key(validator_type: ValidatorType, key: &str) {
    match validator_type {
        ValidatorType::Simple => {
            API_KEY_VALIDATORS.0.write().await.remove_key(key);
        },
        ValidatorType::Complex => {
            API_KEY_VALIDATORS.1.write().await.remove_key(key);
        },
    }
}

pub async fn init_validators(config: Option<ApiKeyConfig>) {
    // 使用默认的内存 nonce 存储
    init_validators_with_nonce_store(config, create_memory_nonce_store_factory()).await;
}

/// 使用指定的 nonce 存储工厂函数初始化验证器
///
/// # 参数
/// * `config` - 可选的 API 密钥验证配置
/// * `nonce_store_factory` - 用于创建 nonce 存储的工厂函数
pub async fn init_validators_with_nonce_store(
    config: Option<ApiKeyConfig>,
    nonce_store_factory: NonceStoreFactory,
) {
    let complex_validator = ComplexApiKeyValidator::with_nonce_store(config, nonce_store_factory);
    *API_KEY_VALIDATORS.1.write().await = complex_validator;
}

#[derive(Debug, Clone)]
pub struct ApiKeyEvent {
    pub api_key: String,
}
