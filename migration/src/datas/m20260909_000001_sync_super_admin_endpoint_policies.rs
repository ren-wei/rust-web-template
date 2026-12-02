use sea_orm_migration::{prelude::*, sea_orm::Statement};

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        let db = manager.get_connection();

        // 清空 ROLE_SUPER 在 built-in 域内的历史策略（旧路径无 /admin 前缀，已无法匹配当前路由）
        let clear_stmt = Statement::from_string(
            manager.get_database_backend(),
            "DELETE FROM casbin_rule WHERE ptype = 'p' AND v0 = 'ROLE_SUPER' AND v1 = 'built-in'"
                .to_string(),
        );
        db.execute(clear_stmt).await?;

        // 按当前 admin 路由注册真实路径写入 ROLE_SUPER 的策略
        // axum 路径参数 {id}/{roleCode} 需转成 Casbin keyMatch2 的 :id/:roleCode 形式
        let insert_rules_stmt = Statement::from_string(
            manager.get_database_backend(),
            r#"
            INSERT INTO casbin_rule (ptype, v0, v1, v2, v3, v4, v5)
            VALUES
            ('p', 'ROLE_SUPER', 'built-in', '/admin/domain', 'GET', '', ''),
            ('p', 'ROLE_SUPER', 'built-in', '/admin/domain', 'POST', '', ''),
            ('p', 'ROLE_SUPER', 'built-in', '/admin/domain', 'PUT', '', ''),
            ('p', 'ROLE_SUPER', 'built-in', '/admin/domain/:id', 'GET', '', ''),
            ('p', 'ROLE_SUPER', 'built-in', '/admin/domain/:id', 'DELETE', '', ''),

            ('p', 'ROLE_SUPER', 'built-in', '/admin/role', 'GET', '', ''),
            ('p', 'ROLE_SUPER', 'built-in', '/admin/role', 'POST', '', ''),
            ('p', 'ROLE_SUPER', 'built-in', '/admin/role', 'PUT', '', ''),
            ('p', 'ROLE_SUPER', 'built-in', '/admin/role/:id', 'GET', '', ''),
            ('p', 'ROLE_SUPER', 'built-in', '/admin/role/:id', 'DELETE', '', ''),

            ('p', 'ROLE_SUPER', 'built-in', '/admin/route', 'GET', '', ''),
            ('p', 'ROLE_SUPER', 'built-in', '/admin/route', 'POST', '', ''),
            ('p', 'ROLE_SUPER', 'built-in', '/admin/route', 'PUT', '', ''),
            ('p', 'ROLE_SUPER', 'built-in', '/admin/route/:id', 'GET', '', ''),
            ('p', 'ROLE_SUPER', 'built-in', '/admin/route/:id', 'DELETE', '', ''),
            ('p', 'ROLE_SUPER', 'built-in', '/admin/route/tree', 'GET', '', ''),
            ('p', 'ROLE_SUPER', 'built-in', '/admin/route/auth-route/:roleId', 'GET', '', ''),

            ('p', 'ROLE_SUPER', 'built-in', '/admin/user', 'GET', '', ''),
            ('p', 'ROLE_SUPER', 'built-in', '/admin/user', 'POST', '', ''),
            ('p', 'ROLE_SUPER', 'built-in', '/admin/user', 'PUT', '', ''),
            ('p', 'ROLE_SUPER', 'built-in', '/admin/user/:id', 'GET', '', ''),
            ('p', 'ROLE_SUPER', 'built-in', '/admin/user/:id', 'DELETE', '', ''),
            ('p', 'ROLE_SUPER', 'built-in', '/admin/user/users', 'GET', '', ''),

            ('p', 'ROLE_SUPER', 'built-in', '/admin/api-endpoint', 'GET', '', ''),
            ('p', 'ROLE_SUPER', 'built-in', '/admin/api-endpoint/tree', 'GET', '', ''),
            ('p', 'ROLE_SUPER', 'built-in', '/admin/api-endpoint/auth-api-endpoint/:roleCode', 'GET', '', ''),

            ('p', 'ROLE_SUPER', 'built-in', '/admin/access-key', 'GET', '', ''),
            ('p', 'ROLE_SUPER', 'built-in', '/admin/access-key', 'POST', '', ''),
            ('p', 'ROLE_SUPER', 'built-in', '/admin/access-key/:id', 'DELETE', '', ''),

            ('p', 'ROLE_SUPER', 'built-in', '/admin/organization', 'GET', '', ''),

            ('p', 'ROLE_SUPER', 'built-in', '/admin/login-log', 'GET', '', ''),
            ('p', 'ROLE_SUPER', 'built-in', '/admin/operation-log', 'GET', '', ''),

            ('p', 'ROLE_SUPER', 'built-in', '/admin/authorization/assign-permission', 'POST', '', ''),
            ('p', 'ROLE_SUPER', 'built-in', '/admin/authorization/assign-routes', 'POST', '', '')
            "#
            .to_string(),
        );

        db.execute(insert_rules_stmt).await?;

        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        let db = manager.get_connection();

        // 删除本迁移写入的 ROLE_SUPER 策略
        let clear_stmt = Statement::from_string(
            manager.get_database_backend(),
            "DELETE FROM casbin_rule WHERE ptype = 'p' AND v0 = 'ROLE_SUPER' AND v1 = 'built-in'"
                .to_string(),
        );
        db.execute(clear_stmt).await?;

        // 恢复历史种子策略（旧路径无 /admin 前缀）
        let insert_legacy_stmt = Statement::from_string(
            manager.get_database_backend(),
            r#"
            INSERT INTO casbin_rule (ptype, v0, v1, v2, v3, v4, v5)
            VALUES
            ('p', 'ROLE_SUPER', 'built-in', '/domain', 'GET', '', ''),
            ('p', 'ROLE_SUPER', 'built-in', '/domain', 'POST', '', ''),
            ('p', 'ROLE_SUPER', 'built-in', '/domain/:id', 'GET', '', ''),
            ('p', 'ROLE_SUPER', 'built-in', '/domain', 'PUT', '', ''),
            ('p', 'ROLE_SUPER', 'built-in', '/domain/:id', 'DELETE', '', ''),

            ('p', 'ROLE_SUPER', 'built-in', '/route', 'GET', '', ''),
            ('p', 'ROLE_SUPER', 'built-in', '/route', 'POST', '', ''),
            ('p', 'ROLE_SUPER', 'built-in', '/route/:id', 'GET', '', ''),
            ('p', 'ROLE_SUPER', 'built-in', '/route', 'PUT', '', ''),
            ('p', 'ROLE_SUPER', 'built-in', '/route/:id', 'DELETE', '', ''),
            ('p', 'ROLE_SUPER', 'built-in', '/route/tree', 'GET', '', ''),
            ('p', 'ROLE_SUPER', 'built-in', '/route/auth-route/:roleId', 'GET', '', ''),

            ('p', 'ROLE_SUPER', 'built-in', '/role', 'GET', '', ''),
            ('p', 'ROLE_SUPER', 'built-in', '/role', 'POST', '', ''),
            ('p', 'ROLE_SUPER', 'built-in', '/role/:id', 'GET', '', ''),
            ('p', 'ROLE_SUPER', 'built-in', '/role', 'PUT', '', ''),
            ('p', 'ROLE_SUPER', 'built-in', '/role/:id', 'DELETE', '', ''),

            ('p', 'ROLE_SUPER', 'built-in', '/user/users', 'GET', '', ''),
            ('p', 'ROLE_SUPER', 'built-in', '/user', 'GET', '', ''),
            ('p', 'ROLE_SUPER', 'built-in', '/user', 'POST', '', ''),
            ('p', 'ROLE_SUPER', 'built-in', '/user/:id', 'GET', '', ''),
            ('p', 'ROLE_SUPER', 'built-in', '/user', 'PUT', '', ''),
            ('p', 'ROLE_SUPER', 'built-in', '/user/:id', 'DELETE', '', ''),

            ('p', 'ROLE_SUPER', 'built-in', '/api-endpoint', 'GET', '', ''),
            ('p', 'ROLE_SUPER', 'built-in', '/api-endpoint/auth-api-endpoint/:roleCode', 'GET', '', ''),
            ('p', 'ROLE_SUPER', 'built-in', '/api-endpoint/tree', 'GET', '', ''),

            ('p', 'ROLE_SUPER', 'built-in', '/access-key', 'GET', '', ''),
            ('p', 'ROLE_SUPER', 'built-in', '/access-key', 'POST', '', ''),
            ('p', 'ROLE_SUPER', 'built-in', '/access-key/:id', 'DELETE', '', ''),

            ('p', 'ROLE_SUPER', 'built-in', '/login-log', 'GET', '', ''),
            ('p', 'ROLE_SUPER', 'built-in', '/operation-log', 'GET', '', ''),

            ('p', 'ROLE_SUPER', 'built-in', '/authorization/assign-permission', 'POST', '', ''),
            ('p', 'ROLE_SUPER', 'built-in', '/authorization/assign-routes', 'POST', '', '')
            "#
            .to_string(),
        );

        db.execute(insert_legacy_stmt).await?;

        Ok(())
    }
}
