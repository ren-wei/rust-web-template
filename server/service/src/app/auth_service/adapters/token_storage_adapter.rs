//! Redis Token 存储适配器

use async_trait::async_trait;
use chrono::Utc;
use redis::{AsyncCommands, RedisError};
use server_core::web::jwt::token_blacklist_key;

use crate::{app::auth_service::ports::TokenStoragePort, helper::redis_helper};

/// Redis Token 存储适配器
#[derive(Clone)]
pub struct RedisTokenStorageAdapter;

impl RedisTokenStorageAdapter {
    pub fn new() -> Self {
        Self
    }
}

#[async_trait]
impl TokenStoragePort for RedisTokenStorageAdapter {
    async fn store_refresh_token(
        &self,
        token: &str,
        user_id: i32,
        username: &str,
        expire_seconds: u64,
    ) -> Result<(), RedisError> {
        let mut redis_conn = redis_helper::get_redis_connection().await?;
        let key = format!("refresh_token:{}", token);
        let value = format!("{}:{}:{}", user_id, username, Utc::now().timestamp());
        redis_conn
            .set_ex::<_, _, ()>(&key, value, expire_seconds)
            .await?;
        Ok(())
    }

    async fn get_refresh_token_info(
        &self,
        token: &str,
    ) -> Result<Option<(i32, String, i64)>, RedisError> {
        let mut redis_conn = redis_helper::get_redis_connection().await?;
        let key = format!("refresh_token:{}", token);
        let value: Option<String> = redis_conn.get(&key).await?;

        Ok(value.and_then(|v| {
            let parts: Vec<&str> = v.split(':').collect();
            if parts.len() >= 3 {
                parts[0].parse::<i32>().ok().map(|user_id| {
                    let username = parts[1].to_string();
                    let created_at = parts[2].parse::<i64>().unwrap_or(0);
                    (user_id, username, created_at)
                })
            } else {
                None
            }
        }))
    }

    async fn delete_refresh_token(&self, token: &str) -> Result<(), RedisError> {
        let mut redis_conn = redis_helper::get_redis_connection().await?;
        let key = format!("refresh_token:{}", token);
        redis_conn.del::<_, ()>(&key).await?;
        Ok(())
    }

    async fn blacklist_token(&self, token: &str, expire_seconds: u64) -> Result<(), RedisError> {
        let mut redis_conn = redis_helper::get_redis_connection().await?;
        let key = token_blacklist_key(token);
        redis_conn
            .set_ex::<_, _, ()>(&key, "1", expire_seconds)
            .await?;
        Ok(())
    }

    async fn is_token_blacklisted(&self, token: &str) -> Result<bool, RedisError> {
        let mut redis_conn = redis_helper::get_redis_connection().await?;
        let key = token_blacklist_key(token);
        let exists: bool = redis_conn.exists(&key).await?;
        Ok(exists)
    }

    async fn add_user_refresh_token(
        &self,
        user_id: i32,
        token: &str,
        expire_seconds: u64,
    ) -> Result<(), RedisError> {
        let mut redis_conn = redis_helper::get_redis_connection().await?;
        let key = format!("user_refresh_tokens:{}", user_id);
        redis_conn.sadd::<_, _, ()>(&key, token).await?;
        redis_conn
            .expire::<_, ()>(&key, expire_seconds as i64)
            .await?;
        Ok(())
    }

    async fn get_user_refresh_tokens(&self, user_id: i32) -> Result<Vec<String>, RedisError> {
        let mut redis_conn = redis_helper::get_redis_connection().await?;
        let key = format!("user_refresh_tokens:{}", user_id);
        let tokens: Vec<String> = redis_conn.smembers(&key).await?;
        Ok(tokens)
    }

    async fn delete_user_refresh_tokens(&self, user_id: i32) -> Result<(), RedisError> {
        let mut redis_conn = redis_helper::get_redis_connection().await?;
        let key = format!("user_refresh_tokens:{}", user_id);
        redis_conn.del::<_, ()>(&key).await?;
        Ok(())
    }
}

impl Default for RedisTokenStorageAdapter {
    fn default() -> Self {
        Self::new()
    }
}
