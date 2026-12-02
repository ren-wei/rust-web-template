#![allow(dead_code)]
use redis::Client;
use server_config::RedisConfig;
use server_global::global::{GLOBAL_PRIMARY_REDIS, get_config};

use crate::{InitError, InitResult, project_error, project_info};

/// 初始化主 Redis（只支持单机；多实例/集群不在应用侧处理）
pub async fn init_primary_redis() -> InitResult {
    let Some(config) = get_config::<RedisConfig>().await else {
        project_error!("Redis config not found");
        return Err("redis config not found".into());
    };

    let client = create_single_connection(&config)
        .await
        .map_err(|e| -> InitError {
            project_error!("Failed to initialize primary Redis: {}", e);
            e.into()
        })?;
    *GLOBAL_PRIMARY_REDIS.write().await = Some(client);
    project_info!("Primary Redis connection initialized (single mode)");
    Ok(())
}

async fn create_single_connection(config: &RedisConfig) -> Result<Client, String> {
    let client = Client::open(config.url.as_str())
        .map_err(|e| format!("Failed to create Redis client: {}", e))?;

    test_single_connection(&client).await?;

    Ok(client)
}

async fn test_single_connection(client: &Client) -> Result<(), String> {
    let mut con = client
        .get_multiplexed_async_connection()
        .await
        .map_err(|e| format!("Failed to create connection manager: {}", e))?;

    let _: String = redis::cmd("PING")
        .query_async(&mut con)
        .await
        .map_err(|e| format!("Failed to connect to Redis: {}", e))?;

    Ok(())
}

/// 主 Redis 客户端（未初始化时为 None）
pub async fn get_primary_redis() -> Option<Client> {
    GLOBAL_PRIMARY_REDIS.read().await.clone()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::initialize_config;
    use log::LevelFilter;
    use redis::AsyncCommands;
    use simple_logger::SimpleLogger;
    use std::sync::Arc;
    use tokio::sync::Mutex;

    static INITIALIZED: Mutex<Option<Arc<()>>> = Mutex::const_new(None);

    fn setup_logger() {
        let _ = SimpleLogger::new().with_level(LevelFilter::Info).init();
    }

    async fn init() {
        let mut initialized = INITIALIZED.lock().await;
        if initialized.is_none() {
            initialize_config("../resources/application.yaml")
                .await
                .unwrap();
            *initialized = Some(Arc::new(()));
        }
    }

    async fn test_redis_basic_operations<C: AsyncCommands>(con: &mut C) -> Result<(), String> {
        let test_key = "test_key";
        let test_value = "test_value";
        // edition 2024 的 never type fallback 变化会让未标注的返回值推断为 `!`，故显式标注 ()
        let _: () = con
            .set(test_key, test_value)
            .await
            .map_err(|e| format!("Failed to set value: {}", e))?;
        project_info!("Successfully set value: {} = {}", test_key, test_value);

        let value: String = con
            .get(test_key)
            .await
            .map_err(|e| format!("Failed to get value: {}", e))?;
        assert_eq!(value, test_value, "Retrieved value does not match");
        project_info!("Successfully retrieved value: {} = {}", test_key, value);

        let deleted: bool = con
            .del(test_key)
            .await
            .map_err(|e| format!("Failed to delete key: {}", e))?;
        assert!(deleted, "Key was not deleted");
        project_info!("Successfully deleted key: {}", test_key);

        Ok(())
    }

    #[ignore = "requires running Redis"]
    #[tokio::test]
    async fn test_primary_redis_connection() {
        setup_logger();
        init().await;

        init_primary_redis().await.unwrap();

        let client = get_primary_redis()
            .await
            .expect("Primary Redis connection does not exist");
        let mut con = client
            .get_multiplexed_async_connection()
            .await
            .expect("Failed to get connection");
        test_redis_basic_operations(&mut con)
            .await
            .expect("Redis operations test failed");
    }
}
