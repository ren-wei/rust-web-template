use sea_orm_migration::{prelude::*, sea_orm::Statement};

#[derive(DeriveMigrationName)]
pub struct Migration;

const RULES: [(&str, &str); 2] = [
    ("ROLE_SUPER", "/admin/scheduled-task/records"),
    ("ROLE_ADMIN", "/admin/scheduled-task/records"),
];

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        let db = manager.get_connection();

        for (role, path) in RULES {
            let sql = format!(
                "INSERT INTO casbin_rule (ptype, v0, v1, v2, v3, v4, v5) VALUES \
                 ('p', '{role}', 'built-in', '{path}', 'GET', '', '') \
                 ON CONFLICT (ptype, v0, v1, v2, v3, v4, v5) DO NOTHING"
            );
            db.execute(Statement::from_string(manager.get_database_backend(), sql))
                .await?;
        }

        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        let db = manager.get_connection();

        for (role, path) in RULES {
            let sql = format!(
                "DELETE FROM casbin_rule WHERE ptype = 'p' AND v0 = '{role}' \
                 AND v1 = 'built-in' AND v2 = '{path}' AND v3 = 'GET'"
            );
            db.execute(Statement::from_string(manager.get_database_backend(), sql))
                .await?;
        }

        Ok(())
    }
}
