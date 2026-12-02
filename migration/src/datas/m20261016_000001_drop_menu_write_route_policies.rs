use sea_orm_migration::{prelude::*, sea_orm::Statement};

#[derive(DeriveMigrationName)]
pub struct Migration;

/// 后台菜单不再提供新增与删除接口，清掉这两个路径上的既有策略行
///
/// 菜单条目改由迁移直接写入 `sys_menu`，接口层只保留查询与更新；
/// 路径里的参数用 `:id` 形式（与既有策略一致）。
const RULES: [(&str, &str); 2] = [("/admin/route", "POST"), ("/admin/route/:id", "DELETE")];

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        let db = manager.get_connection();

        for (path, method) in RULES {
            let sql = format!(
                "DELETE FROM casbin_rule WHERE ptype = 'p' AND v2 = '{path}' AND v3 = '{method}'"
            );
            db.execute(Statement::from_string(manager.get_database_backend(), sql))
                .await?;
        }

        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        let db = manager.get_connection();

        for (path, method) in RULES {
            let sql = format!(
                "INSERT INTO casbin_rule (ptype, v0, v1, v2, v3, v4, v5) VALUES \
                 ('p', 'ROLE_SUPER', 'built-in', '{path}', '{method}', '', '') \
                 ON CONFLICT (ptype, v0, v1, v2, v3, v4, v5) DO NOTHING"
            );
            db.execute(Statement::from_string(manager.get_database_backend(), sql))
                .await?;
        }

        Ok(())
    }
}
