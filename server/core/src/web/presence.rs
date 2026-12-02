//! 用户在线心跳（Redis）
//!
//! 写入方是 APP 认证中间件（`server/middleware/src/app_jwt.rs`）：每个校验通过的带 Token
//! 请求刷新一次心跳；读取方是后台用户运营（`admin/customer_service`），用它判定「最近在线」。
//! 两侧必须共用这里的键、TTL 与值格式，否则展示出来的在线状态会和实际心跳错位。

use std::time::{SystemTime, UNIX_EPOCH};

/// 心跳有效期（秒）：5 分钟内有请求活动即视为在线
pub const USER_PRESENCE_TTL_SECONDS: u64 = 300;

/// 在线心跳键
pub fn user_presence_key(user_id: i32) -> String {
    format!("user_presence:{user_id}")
}

/// 在线心跳值：刷新时刻的毫秒时间戳
///
/// 判定在线只看键是否存在；值只用于排查「最后一次活动是什么时候」。
pub fn user_presence_value(now: SystemTime) -> String {
    match now.duration_since(UNIX_EPOCH) {
        Ok(elapsed) => elapsed.as_millis().to_string(),
        Err(_) => "0".to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn presence_key_is_scoped_by_user_id() {
        assert_eq!(user_presence_key(7), "user_presence:7");
        assert_ne!(user_presence_key(7), user_presence_key(8));
    }

    #[test]
    fn presence_ttl_matches_five_minutes() {
        assert_eq!(USER_PRESENCE_TTL_SECONDS, 300);
    }

    #[test]
    fn presence_value_is_millis_timestamp() {
        assert_eq!(
            user_presence_value(SystemTime::UNIX_EPOCH),
            "0",
            "纪元时刻应为 0 毫秒"
        );
        let value = user_presence_value(SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(3));
        assert_eq!(value, "3000");
    }
}
