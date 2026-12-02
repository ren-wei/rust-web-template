use sea_orm_migration::{prelude::*, sea_orm::Statement};

#[derive(DeriveMigrationName)]
pub struct Migration;

/// 平台账号管理（后台查看注册用户、启封账号）的策略
///
/// axum 的路径参数 `{id}` 要写成 Casbin keyMatch2 的 `:id`，否则匹配不上真实请求路径。
const RULES: [(&str, &str, &str); 6] = [
    ("ROLE_SUPER", "/admin/customer", "GET"),
    ("ROLE_SUPER", "/admin/customer/:id", "GET"),
    ("ROLE_SUPER", "/admin/customer/:id/status", "PUT"),
    ("ROLE_ADMIN", "/admin/customer", "GET"),
    ("ROLE_ADMIN", "/admin/customer/:id", "GET"),
    ("ROLE_ADMIN", "/admin/customer/:id/status", "PUT"),
];

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        let db = manager.get_connection();

        for (role, path, method) in RULES {
            let sql = format!(
                "INSERT INTO casbin_rule (ptype, v0, v1, v2, v3, v4, v5) VALUES \
                 ('p', '{role}', 'built-in', '{path}', '{method}', '', '') \
                 ON CONFLICT (ptype, v0, v1, v2, v3, v4, v5) DO NOTHING"
            );
            db.execute(Statement::from_string(manager.get_database_backend(), sql))
                .await?;
        }

        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        let db = manager.get_connection();

        let clear_stmt = Statement::from_string(
            manager.get_database_backend(),
            "DELETE FROM casbin_rule WHERE ptype = 'p' AND v1 = 'built-in' \
             AND v2 LIKE '/admin/customer%'"
                .to_string(),
        );
        db.execute(clear_stmt).await?;

        Ok(())
    }
}
