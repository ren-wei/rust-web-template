use redis::{ErrorKind, RedisError, aio::MultiplexedConnection};
use server_global::global::GLOBAL_PRIMARY_REDIS;

/// 获取主 Redis 连接
pub async fn get_redis_connection() -> Result<MultiplexedConnection, RedisError> {
    let client =
        GLOBAL_PRIMARY_REDIS.read().await.clone().ok_or_else(|| {
            RedisError::from((ErrorKind::IoError, "Primary Redis not initialized"))
        })?;

    client.get_multiplexed_async_connection().await
}
