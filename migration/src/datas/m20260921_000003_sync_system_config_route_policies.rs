use sea_orm_migration::{prelude::*, sea_orm::Statement};

#[derive(DeriveMigrationName)]
pub struct Migration;

// 系统配置接口策略：超管与运营管理员都可查看 / 保存后台「参数设置」
const RULES: [(&str, &str, &str); 4] = [
    ("ROLE_SUPER", "/admin/settings/system", "GET"),
    ("ROLE_SUPER", "/admin/settings/system", "PUT"),
    ("ROLE_ADMIN", "/admin/settings/system", "GET"),
    ("ROLE_ADMIN", "/admin/settings/system", "PUT"),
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

        for (role, path, method) in RULES {
            let sql = format!(
                "DELETE FROM casbin_rule WHERE ptype = 'p' AND v0 = '{role}' \
                 AND v1 = 'built-in' AND v2 = '{path}' AND v3 = '{method}'"
            );
            db.execute(Statement::from_string(manager.get_database_backend(), sql))
                .await?;
        }

        Ok(())
    }
}
