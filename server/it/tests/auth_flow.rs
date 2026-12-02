//! 流程：后台认证（未登录 → 登录 → 用登录态访问受保护接口）
//!
//! 「一个流程一个文件」的样板：自上而下按流程步骤走，断言既覆盖 HTTP 层
//! （业务码、关键字段），也覆盖落库结果（L2）。新增流程时照这个结构建
//! `tests/<domain>_flow.rs` 即可。

use std::time::Duration;

use server_it::harness::{Harness, harness};

const ADMIN_IDENTIFIER: &str = "root";
const ADMIN_PASSWORD: &str = "123456";

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn admin_login_then_use_session() {
    let Some(it) = harness().await else {
        return;
    };

    // 1. 未登录：受保护接口拒绝
    it.get("/admin/auth/getUserInfo", None)
        .await
        .assert_code(401);

    let login_logs_before = it.query_i64(COUNT_LOGIN_LOGS).await;

    // 2. 登录：返回 token 与 refresh_token
    let login = it
        .post_form(
            "/admin/auth/login",
            None,
            &[
                ("identifier", ADMIN_IDENTIFIER),
                ("password", ADMIN_PASSWORD),
            ],
        )
        .await;
    login.assert_ok();
    let token = login.data()["token"]
        .as_str()
        .unwrap_or_else(|| panic!("登录应返回 token｜{}", login.brief()))
        .to_string();
    assert!(
        login.data()["refresh_token"].is_string(),
        "登录应返回 refresh_token｜{}",
        login.brief()
    );

    // 3. 用登录拿到的 token 访问受保护接口
    let info = it.get("/admin/auth/getUserInfo", Some(&token)).await;
    info.assert_ok();
    assert_eq!(info.data()["userId"], "1", "｜{}", info.brief());
    assert_eq!(
        info.data()["userName"],
        ADMIN_IDENTIFIER,
        "｜{}",
        info.brief()
    );
    assert!(
        info.data()["roles"]
            .as_array()
            .is_some_and(|roles| roles.iter().any(|role| role == "ROLE_SUPER")),
        "登录态应带 ROLE_SUPER｜{}",
        info.brief()
    );

    // 4. 落库：登录日志（事件监听器异步写，轮询等待）
    let login_logs_after = wait_for_count(it, COUNT_LOGIN_LOGS, login_logs_before + 1).await;
    assert!(
        login_logs_after > login_logs_before,
        "登录应写入 sys_login_log：登录前 {login_logs_before}、登录后 {login_logs_after}"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn admin_login_rejects_bad_credentials() {
    let Some(it) = harness().await else {
        return;
    };

    // 失败计数会保留 15 分钟，重复跑测试前先清掉本用例的计数与锁定
    reset_login_lock(it, ADMIN_IDENTIFIER).await;
    reset_login_lock(it, "NoSuchUser").await;

    // 密码不匹配返回 WrongPassword(1502)；哈希无法解析这类异常才是 AuthenticationFailed(1503)
    it.post_form(
        "/admin/auth/login",
        None,
        &[
            ("identifier", ADMIN_IDENTIFIER),
            ("password", "wrong-password"),
        ],
    )
    .await
    .assert_code(1502);

    it.post_form(
        "/admin/auth/login",
        None,
        &[("identifier", "NoSuchUser"), ("password", "wrong-password")],
    )
    .await
    .assert_code(1501);
}

/// 同一 IP 只锁定被反复试错的账号，不影响该 IP 下的其他账号
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn admin_login_locks_only_the_targeted_ip_account_pair() {
    let Some(it) = harness().await else {
        return;
    };

    // 每次运行使用独立账号名，避免与历史失败计数互相影响
    let identifier = format!("NoSuchUser-{}", std::process::id());
    let other_identifier = format!("NoSuchUser-other-{}", std::process::id());
    reset_login_lock(it, &identifier).await;
    reset_login_lock(it, &other_identifier).await;

    for _ in 0..4 {
        it.post_form(
            "/admin/auth/login",
            None,
            &[("identifier", &identifier), ("password", "wrong-password")],
        )
        .await
        .assert_code(1501);
    }

    it.post_form(
        "/admin/auth/login",
        None,
        &[("identifier", &identifier), ("password", "wrong-password")],
    )
    .await
    .assert_code(1514);

    // 同一 IP 下的其他账号仍可正常走到凭证校验
    it.post_form(
        "/admin/auth/login",
        None,
        &[
            ("identifier", &other_identifier),
            ("password", "wrong-password"),
        ],
    )
    .await
    .assert_code(1501);

    reset_login_lock(it, &identifier).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn admin_login_rejects_invalid_payload() {
    let Some(it) = harness().await else {
        return;
    };

    // 密码长度不足，参数校验先拦下来（业务码 400 段）
    let resp = it
        .post_form(
            "/admin/auth/login",
            None,
            &[("identifier", ADMIN_IDENTIFIER), ("password", "123")],
        )
        .await;
    assert!(
        !resp.success() && resp.code() != 1502,
        "参数校验应先于登录逻辑｜{}",
        resp.brief()
    );
}

const COUNT_LOGIN_LOGS: &str = "SELECT count(*) AS v FROM sys_login_log";

/// 清除测试客户端 IP 下指定账号的失败计数与锁定标记
async fn reset_login_lock(it: &Harness, identifier: &str) {
    let Some(mut conn) = it.redis_conn().await else {
        return;
    };
    let keys = [
        format!("admin:login:fail:127.0.0.1:{identifier}"),
        format!("admin:login:lock:127.0.0.1:{identifier}"),
    ];
    let _: Result<usize, _> = redis::AsyncCommands::del(&mut conn, &keys).await;
}

/// 轮询等待计数达标（异步事件监听器写入，给一点时间）
async fn wait_for_count(it: &Harness, sql: &str, at_least: i64) -> i64 {
    let mut value = it.query_i64(sql).await;
    for _ in 0..40 {
        if value >= at_least {
            return value;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
        value = it.query_i64(sql).await;
    }
    value
}
