use sea_orm_migration::{prelude::*, sea_orm::Statement};

#[derive(DeriveMigrationName)]
pub struct Migration;

/// 模板只内置一个后台账号：`root`（超级管理员，绑定 `ROLE_SUPER`）。
///
/// 它是 `sys_user` 与后台登录链路的冒烟锚点：能登录、能看到全部内置菜单与接口。
/// 其余角色（`ROLE_ADMIN` / `ROLE_USER`）保留在 `sys_role` 里作为 RBAC 示例，
/// 但不预置成员——需要时在「系统管理 → 系统账号」里自建，避免公开仓库泄露弱口令账号。
#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        let db = manager.get_connection();

        let insert_stmt = Statement::from_string(
            manager.get_database_backend(),
            r#"
            INSERT INTO sys_user (id, username, password, domain, built_in, avatar, email, phone_number, nick_name, status, created_at, created_by, updated_at, updated_by)
            VALUES
            ('1', 'root', '$argon2id$v=19$m=19456,t=2,p=1$8TC8kz2KUf0ytBWeFn5CZA$UgL+qvhpeNyijDBfL4A90KjdXOJ7tNP77RrufQhOkgg', 'built-in', true, '', 'root@example.com', '13000000001', '超级管理员', 'enabled', '2024-05-15 00:00:00.000', '-1', NULL, NULL
            "#.to_string(),
        );

        db.execute(insert_stmt).await?;

        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        let db = manager.get_connection();

        // 删除插入的数据
        // 连 2 / 3 一起清掉：更早的种子预置过三个账号，down 要把它们也收回去
        let delete_stmt = Statement::from_string(
            manager.get_database_backend(),
            "DELETE FROM sys_user WHERE id IN ('1', '2', '3')".to_string(),
        );
        db.execute(delete_stmt).await?;

        Ok(())
    }
}
