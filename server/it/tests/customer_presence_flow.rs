//! 流程：客户端用户在线状态
//!
//! 心跳由 APP 认证中间件写入（每个校验通过的带 Token 请求刷新一次，5 分钟过期），
//! 后台用户列表据此给出「最近在线」。这里覆盖完整链路：请求 → 心跳 → 后台展示。

use redis::AsyncCommands;
use serde_json::Value;
use server_core::web::presence::{USER_PRESENCE_TTL_SECONDS, user_presence_key};
use server_it::harness::{Harness, fixtures, harness};

/// 用户列表里指定用户的 `isOnline`
fn is_online(records: &Value, user_id: i32) -> bool {
    let rows = records
        .as_array()
        .unwrap_or_else(|| panic!("用户列表应返回 records 数组｜{records}"));
    let row = rows
        .iter()
        .find(|row| row["id"].as_i64() == Some(i64::from(user_id)))
        .unwrap_or_else(|| panic!("用户列表应包含用户 {user_id}｜{records}"));
    row["isOnline"]
        .as_bool()
        .unwrap_or_else(|| panic!("用户列表应返回 isOnline 字段｜{row}"))
}

/// 读取用户列表记录（用 keywords 缩小到本文件的测试用户）
async fn list_records(it: &Harness) -> Value {
    let resp = it
        .get(
            "/admin/customer?current=1&size=50&keywords=presence",
            Some(it.admin_token()),
        )
        .await;
    resp.assert_ok();
    resp.data()["records"].clone()
}

/// 清掉历史心跳，避免上一次运行留下的键让「未在线」断言变成假阳性
async fn clear_presence(it: &Harness, user_ids: &[i32]) {
    let mut conn = it
        .redis_conn()
        .await
        .expect("集成测试需要 Redis（在线心跳依赖它）");
    for user_id in user_ids {
        let _: i64 = conn
            .del(user_presence_key(*user_id))
            .await
            .expect("清理在线心跳失败");
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn app_request_marks_customer_recently_online() {
    let Some(it) = harness().await else {
        return;
    };

    let active_id = it.ensure_app_user("presence-active").await;
    let idle_id = it.ensure_app_user("presence-idle").await;
    clear_presence(it, &[active_id, idle_id]).await;
    // 1. 没有心跳：两个用户都不在线
    let records = list_records(it).await;
    assert!(!is_online(&records, active_id), "未发请求的用户不应在线");
    assert!(!is_online(&records, idle_id), "未发请求的用户不应在线");

    // 2. 其中一个用户发一个普通的已登录请求（走完整中间件链）
    let token = fixtures::app_token(active_id).await;
    it.get("/app/v1/auth/user-info", Some(&token))
        .await
        .assert_ok();

    // 3. 后台列表：只有刚发过请求的用户被标成最近在线
    let records = list_records(it).await;
    assert!(
        is_online(&records, active_id),
        "发过请求的用户应显示最近在线"
    );
    assert!(!is_online(&records, idle_id), "另一个用户仍应离线");

    // 4. 心跳键带 TTL：空闲 5 分钟后自动下线
    let mut conn = it.redis_conn().await.expect("集成测试需要 Redis");
    let ttl: i64 = conn
        .ttl(user_presence_key(active_id))
        .await
        .expect("读取在线心跳 TTL 失败");
    assert!(
        ttl > 0 && ttl <= USER_PRESENCE_TTL_SECONDS as i64,
        "心跳键 TTL 应在 0..={} 秒内，实际 {ttl}",
        USER_PRESENCE_TTL_SECONDS
    );
}
