use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

/// 账号注销冻结期字段（纯新增，expand/contract）
///
/// 冻结期不新增 `status` 枚举值，仍允许登录与只读访问；写接口由认证中间件按
/// `deletion_effective_at IS NOT NULL AND deletion_completed_at IS NULL` 统一拒绝。
#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .get_connection()
            .execute_unprepared(
                r#"
                ALTER TABLE tb_user
                    ADD COLUMN IF NOT EXISTS deletion_requested_at timestamp,
                    ADD COLUMN IF NOT EXISTS deletion_effective_at timestamp,
                    ADD COLUMN IF NOT EXISTS deletion_cancelled_at timestamp,
                    ADD COLUMN IF NOT EXISTS deletion_completed_at timestamp,
                    ADD COLUMN IF NOT EXISTS deletion_reason varchar(255);

                CREATE INDEX IF NOT EXISTS idx_tb_user_deletion_due
                    ON tb_user(deletion_effective_at)
                    WHERE deletion_effective_at IS NOT NULL
                      AND deletion_completed_at IS NULL;
                "#,
            )
            .await?;

        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .get_connection()
            .execute_unprepared(
                r#"
                DROP INDEX IF EXISTS idx_tb_user_deletion_due;

                ALTER TABLE tb_user
                    DROP COLUMN IF EXISTS deletion_reason,
                    DROP COLUMN IF EXISTS deletion_completed_at,
                    DROP COLUMN IF EXISTS deletion_cancelled_at,
                    DROP COLUMN IF EXISTS deletion_effective_at,
                    DROP COLUMN IF EXISTS deletion_requested_at;
                "#,
            )
            .await?;

        Ok(())
    }
}
