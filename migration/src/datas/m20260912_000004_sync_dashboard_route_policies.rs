use sea_orm_migration::{prelude::*, sea_orm::Statement};

#[derive(DeriveMigrationName)]
pub struct Migration;

const RULES: [(&str, &str, &str); 2] = [
    ("ROLE_SUPER", "/admin/dashboard/stats", "GET"),
    ("ROLE_ADMIN", "/admin/dashboard/stats", "GET"),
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

        for (role, path, method) in [
            ("ROLE_SUPER", "/admin/dashboard/realtime", "GET"),
            ("ROLE_ADMIN", "/admin/dashboard/realtime", "GET"),
        ] {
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
        for role in ["ROLE_SUPER", "ROLE_ADMIN"] {
            for path in ["/admin/dashboard/stats", "/admin/dashboard/realtime"] {
                let sql = format!(
                    "DELETE FROM casbin_rule WHERE ptype = 'p' AND v0 = '{role}' \
                     AND v1 = 'built-in' AND v2 = '{path}' AND v3 = 'GET'"
                );
                db.execute(Statement::from_string(manager.get_database_backend(), sql))
                    .await?;
            }
        }
        Ok(())
    }
}
