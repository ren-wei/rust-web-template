//! 后台登录失败锁定适配器（Redis）
//!
//! 失败计数与锁定按「客户端 IP + 账号」隔离：同一 IP 下其他账号不受影响。
//! Redis 不可用时放行登录，避免缓存故障把管理员全部挡在门外。

use async_trait::async_trait;
use server_global::project_warn;

use crate::{
    admin::sys_auth_service::ports::{
        LOGIN_FAIL_LIMIT, LOGIN_FAIL_WINDOW_SECS, LOGIN_LOCK_SECS, LoginAttemptPort,
    },
    helper::redis_helper,
};

const FAILURE_KEY_PREFIX: &str = "admin:login:fail";
const LOCK_KEY_PREFIX: &str = "admin:login:lock";

/// 失败计数 + 达阈值加锁，保证计数、过期与锁定一次完成
const RECORD_FAILURE_SCRIPT: &str = r#"
local count = redis.call('INCR', KEYS[1])
if count == 1 then
    redis.call('EXPIRE', KEYS[1], ARGV[1])
end
if count >= tonumber(ARGV[2]) then
    redis.call('SET', KEYS[2], '1', 'EX', ARGV[3])
    return tonumber(ARGV[3])
end
return 0
"#;

/// Redis 登录失败锁定适配器
#[derive(Debug, Default, Clone, Copy)]
pub struct LoginAttemptAdapter;

impl LoginAttemptAdapter {
    pub fn new() -> Self {
        Self
    }

    fn failure_key(client_ip: &str, identifier: &str) -> String {
        format!("{FAILURE_KEY_PREFIX}:{client_ip}:{identifier}")
    }

    fn lock_key(client_ip: &str, identifier: &str) -> String {
        format!("{LOCK_KEY_PREFIX}:{client_ip}:{identifier}")
    }
}

#[async_trait]
impl LoginAttemptPort for LoginAttemptAdapter {
    async fn lock_remaining_secs(&self, client_ip: &str, identifier: &str) -> Option<u64> {
        let mut conn = match redis_helper::get_redis_connection().await {
            Ok(conn) => conn,
            Err(err) => {
                project_warn!(
                    "Login lock check skipped: Redis unavailable, allowing login. err={}",
                    err
                );
                return None;
            },
        };

        let key = Self::lock_key(client_ip, identifier);
        match redis::AsyncCommands::ttl(&mut conn, key).await {
            Ok(ttl) if ttl > 0 => Some(ttl as u64),
            // 锁定键没有过期时间时按默认锁定时长兜底
            Ok(-1) => Some(LOGIN_LOCK_SECS),
            Ok(_) => None,
            Err(err) => {
                project_warn!(
                    "Login lock check failed, allowing login: ip={}, identifier={}, err={}",
                    client_ip,
                    identifier,
                    err
                );
                None
            },
        }
    }

    async fn record_failure(&self, client_ip: &str, identifier: &str) -> Option<u64> {
        let mut conn = match redis_helper::get_redis_connection().await {
            Ok(conn) => conn,
            Err(err) => {
                project_warn!(
                    "Login failure not counted: Redis unavailable. ip={}, identifier={}, err={}",
                    client_ip,
                    identifier,
                    err
                );
                return None;
            },
        };

        let remaining: Result<i64, _> = redis::Script::new(RECORD_FAILURE_SCRIPT)
            .key(Self::failure_key(client_ip, identifier))
            .key(Self::lock_key(client_ip, identifier))
            .arg(LOGIN_FAIL_WINDOW_SECS)
            .arg(LOGIN_FAIL_LIMIT)
            .arg(LOGIN_LOCK_SECS)
            .invoke_async(&mut conn)
            .await;

        match remaining {
            Ok(seconds) if seconds > 0 => Some(seconds as u64),
            Ok(_) => None,
            Err(err) => {
                project_warn!(
                    "Login failure counting failed: ip={}, identifier={}, err={}",
                    client_ip,
                    identifier,
                    err
                );
                None
            },
        }
    }

    async fn clear(&self, client_ip: &str, identifier: &str) {
        let mut conn = match redis_helper::get_redis_connection().await {
            Ok(conn) => conn,
            Err(err) => {
                project_warn!(
                    "Login failure counter not cleared: Redis unavailable. ip={}, identifier={}, err={}",
                    client_ip,
                    identifier,
                    err
                );
                return;
            },
        };

        let keys = [
            Self::failure_key(client_ip, identifier),
            Self::lock_key(client_ip, identifier),
        ];
        let deleted: Result<usize, _> = redis::AsyncCommands::del(&mut conn, &keys).await;
        if let Err(err) = deleted {
            project_warn!(
                "Login failure counter clear failed: ip={}, identifier={}, err={}",
                client_ip,
                identifier,
                err
            );
        }
    }
}
