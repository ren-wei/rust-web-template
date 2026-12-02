//! 流程用例共用的前置数据与查询
//!
//! 「库里已经有一条记录」这类前置状态优先用纯 SQL 直接写（`it.exec` / `it.query_i64`），
//! 比走接口短得多；需要验证装配链的地方仍然走 HTTP。
//! 新增业务后，参考原仓库把「造数据」助手补回这里。

use super::test_token;
use server_constant::definition::Audience;

/// 按线上同一套密钥签发 App Token
pub async fn app_token(user_id: i32) -> String {
    test_token(
        Audience::MobileApp,
        &user_id.to_string(),
        "ROLE_USER",
        "built-in",
    )
    .await
}
