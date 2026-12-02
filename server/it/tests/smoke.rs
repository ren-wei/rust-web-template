//! L3 冒烟：装配链是否打通
//!
//! 只验证「配置 → 连接池 → JWT → Casbin → 业务服务」这条链，
//! 不验证具体业务规则——那是各领域用例的事。
//!
//! 依赖不可用时直接失败（`harness()` 会 panic）。

use server_it::harness::harness;

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn health_endpoint_is_alive() {
    let Some(it) = harness().await else {
        return;
    };

    let resp = it.get("/health", None).await;
    resp.assert_http_code(200);
    assert_eq!(resp.text(), "ok");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn unknown_route_returns_404() {
    let Some(it) = harness().await else {
        return;
    };

    it.get("/no/such/route", None).await.assert_http_code(404);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn protected_route_rejects_missing_token() {
    let Some(it) = harness().await else {
        return;
    };

    it.get("/admin/customer?current=1&size=10", None)
        .await
        .assert_code(401);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn admin_token_passes_jwt_and_casbin() {
    let Some(it) = harness().await else {
        return;
    };

    let resp = it
        .get("/admin/customer?current=1&size=10", Some(it.admin_token()))
        .await;
    resp.assert_ok();
    assert!(
        resp.data()["records"].is_array(),
        "列表接口应返回分页结构｜{}",
        resp.brief()
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn app_audience_token_is_rejected_by_admin_router() {
    let Some(it) = harness().await else {
        return;
    };

    // 同一把密钥、同一个 HTTP 头，但 audience 属于 App：管理端必须拒绝
    let app_token = server_it::harness::test_token(
        server_constant::definition::Audience::MobileApp,
        "101",
        "ROLE_CUSTOMER",
        "built-in",
    )
    .await;

    it.get("/admin/customer?current=1&size=10", Some(&app_token))
        .await
        .assert_code(401);
}

/// Casbin 的授权粒度：同一受众下，未授予策略的角色必须被拒
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn unauthorized_role_is_rejected_by_casbin() {
    let Some(it) = harness().await else {
        return;
    };

    // 内置管理员（唯一的种子账号 root / ROLE_SUPER）在 seed 里拿到了平台账号读取策略
    it.get("/admin/customer?current=1&size=10", Some(it.admin_token()))
        .await
        .assert_ok();

    // ROLE_USER 没有该路由的策略（seed 里它甚至没有成员）：JWT 通过，Casbin 拒绝
    let user_token = server_it::harness::test_token(
        server_constant::definition::Audience::ManagementPlatform,
        "102",
        "ROLE_USER",
        "built-in",
    )
    .await;
    it.get("/admin/customer?current=1&size=10", Some(&user_token))
        .await
        .assert_code(403);
}
