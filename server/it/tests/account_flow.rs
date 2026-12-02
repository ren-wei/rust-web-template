//! 流程：App 账号（登录标识与显示名）
//!
//! 账号调整后的两条硬约束：
//! 1. 登录只认邮箱 / 手机号，用户名只是显示名，不能用来登录；
//! 2. 显示名可编辑、可重复，保存前后都按「去首尾空格、1-50 字符」校验。

use serde_json::json;

use server_it::harness::fixtures::app_token;
use server_it::harness::harness;

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn login_accepts_email_but_rejects_username() {
    let Some(it) = harness().await else {
        return;
    };

    let username = "it_auth_login_email";
    it.ensure_app_user(username).await;
    let email = format!("{username}@it.test");

    let ok = it
        .post_json(
            "/app/v1/auth/login",
            None,
            &json!({
                "identifier": email,
                "password": "123456",
                "verificationCode": "123456",
            }),
        )
        .await;
    ok.assert_ok();
    assert!(
        !ok.data()["token"].as_str().unwrap_or_default().is_empty(),
        "邮箱登录应返回访问令牌｜{}",
        ok.brief()
    );

    // 用户名不再是登录标识，服务端应直接按「缺少邮箱/手机号」拒绝
    let rejected = it
        .post_json(
            "/app/v1/auth/login",
            None,
            &json!({
                "identifier": username,
                "password": "123456",
                "verificationCode": "123456",
            }),
        )
        .await;
    rejected.assert_code(2016);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn profile_update_trims_and_allows_duplicate_username() {
    let Some(it) = harness().await else {
        return;
    };

    let user_a = it.ensure_app_user("it_auth_profile_a").await;
    let user_b = it.ensure_app_user("it_auth_profile_b").await;
    let token_a = app_token(user_a).await;
    let token_b = app_token(user_b).await;

    // 保存时去掉首尾空格，响应与用户信息都以新显示名为准
    let updated = it
        .put_json(
            "/app/v1/auth/profile",
            Some(&token_a),
            &json!({ "username": "  同名显示  " }),
        )
        .await;
    updated.assert_ok();
    assert_eq!(updated.data()["username"], "同名显示");

    let info = it.get("/app/v1/auth/user-info", Some(&token_a)).await;
    info.assert_ok();
    assert_eq!(info.data()["username"], "同名显示");
    assert_eq!(
        it.query_values::<String>(&format!(
            "SELECT username AS v FROM tb_user WHERE id = {user_a}"
        ))
        .await,
        vec!["同名显示".to_string()],
        "显示名应去掉首尾空格后落库"
    );

    // 另一个用户可以使用完全相同的显示名
    let duplicate = it
        .put_json(
            "/app/v1/auth/profile",
            Some(&token_b),
            &json!({ "username": "同名显示" }),
        )
        .await;
    duplicate.assert_ok();
    assert_eq!(duplicate.data()["username"], "同名显示");

    // 空白显示名由服务层拒绝
    let blank = it
        .put_json(
            "/app/v1/auth/profile",
            Some(&token_a),
            &json!({ "username": "   " }),
        )
        .await;
    blank.assert_code(2017);

    // 超长显示名在接口校验层就被挡住
    let too_long = it
        .put_json(
            "/app/v1/auth/profile",
            Some(&token_a),
            &json!({ "username": "a".repeat(51) }),
        )
        .await;
    too_long.assert_http_code(400);
}
