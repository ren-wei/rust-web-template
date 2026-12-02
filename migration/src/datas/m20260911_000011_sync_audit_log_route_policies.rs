use sea_orm_migration::{prelude::*, sea_orm::Statement};

#[derive(DeriveMigrationName)]
pub struct Migration;

/// 审计日志查看与导出接口的访问策略：
/// 超级管理员与运营管理员均可查看/导出登录日志与操作日志
const RULES: [(&str, &str); 4] = [
    ("/admin/login-log", "GET"),
    ("/admin/login-log/export", "GET"),
    ("/admin/operation-log", "GET"),
    ("/admin/operation-log/export", "GET"),
];

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        let db = manager.get_connection();

        for (path, method) in RULES {
            let sql = format!(
                "INSERT INTO casbin_rule (ptype, v0, v1, v2, v3, v4, v5) VALUES \
                 ('p', 'ROLE_SUPER', 'built-in', '{path}', '{method}', '', ''), \
                 ('p', 'ROLE_ADMIN', 'built-in', '{path}', '{method}', '', '') \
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
             AND (v2 LIKE '/admin/login-log%' OR v2 LIKE '/admin/operation-log%')"
                .to_string(),
        );
        db.execute(clear_stmt).await?;

        Ok(())
    }
}
