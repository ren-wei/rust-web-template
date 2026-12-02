use sea_orm_migration::{prelude::*, sea_orm::Statement};

#[derive(DeriveMigrationName)]
pub struct Migration;

/// 唯一的内置账号 `root`（id=1）→ `ROLE_SUPER`（id=1）。
/// 其余角色不预置成员，见 `m20241024_033005_insert_sys_user.rs` 的说明。
#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        let db = manager.get_connection();

        let insert_user_role_stmt = Statement::from_string(
            manager.get_database_backend(),
            r#"
            INSERT INTO sys_user_role (user_id, role_id)
            VALUES
            (1, 1)
            "#
            .to_string(),
        );

        db.execute(insert_user_role_stmt).await?;

        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        let db = manager.get_connection();

        // 删除插入的数据
        let delete_stmt = Statement::from_string(
            manager.get_database_backend(),
            "DELETE FROM sys_user_role WHERE user_id IN (1, 2, 3)".to_string(),
        );
        db.execute(delete_stmt).await?;

        Ok(())
    }
}
