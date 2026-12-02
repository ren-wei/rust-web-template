//! 用户在线状态 Redis 适配器
//! 批量读取 APP 认证中间件写入的心跳键，判定「最近在线」

use async_trait::async_trait;
use redis::AsyncCommands;
use server_core::web::presence::user_presence_key;
use std::collections::HashSet;

use super::super::errors::CustomerError;
use super::super::ports::CustomerPresencePort;
use crate::helper::redis_helper;

/// 在线状态 Redis 适配器
#[derive(Clone, Default)]
pub struct RedisCustomerPresenceAdapter;

impl RedisCustomerPresenceAdapter {
    pub fn new() -> Self {
        Self
    }
}

#[async_trait]
impl CustomerPresencePort for RedisCustomerPresenceAdapter {
    async fn find_online_user_ids(&self, user_ids: &[i32]) -> Result<HashSet<i32>, CustomerError> {
        if user_ids.is_empty() {
            return Ok(HashSet::new());
        }

        let mut connection = redis_helper::get_redis_connection().await?;
        let keys: Vec<String> = user_ids
            .iter()
            .map(|user_id| user_presence_key(*user_id))
            .collect();
        let values: Vec<Option<String>> = connection.get(&keys).await?;

        Ok(user_ids
            .iter()
            .copied()
            .zip(values)
            .filter_map(|(user_id, value)| value.map(|_| user_id))
            .collect())
    }
}
