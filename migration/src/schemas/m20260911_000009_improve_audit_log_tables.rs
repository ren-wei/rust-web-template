use sea_orm_migration::{prelude::*, schema::*};

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        // 登录日志补充「结果」维度：成功/失败及失败原因
        manager
            .alter_table(
                Table::alter()
                    .table(SysLoginLog::Table)
                    .add_column(
                        string_len(SysLoginLog::Result, 20)
                            .not_null()
                            .default(Expr::val("success")),
                    )
                    .add_column(string_len_null(SysLoginLog::FailReason, 255))
                    .to_owned(),
            )
            .await?;

        // 审计列表均按 created_at 倒序分页，补索引避免全表排序
        manager
            .create_index(
                Index::create()
                    .if_not_exists()
                    .name("idx_sys_login_log_created_at")
                    .table(SysLoginLog::Table)
                    .col(SysLoginLog::CreatedAt)
                    .to_owned(),
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .if_not_exists()
                    .name("idx_sys_operation_log_created_at")
                    .table(SysOperationLog::Table)
                    .col(SysOperationLog::CreatedAt)
                    .to_owned(),
            )
            .await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .drop_index(
                Index::drop()
                    .if_exists()
                    .name("idx_sys_operation_log_created_at")
                    .to_owned(),
            )
            .await?;

        manager
            .drop_index(
                Index::drop()
                    .if_exists()
                    .name("idx_sys_login_log_created_at")
                    .to_owned(),
            )
            .await?;

        manager
            .alter_table(
                Table::alter()
                    .table(SysLoginLog::Table)
                    .drop_column(SysLoginLog::FailReason)
                    .drop_column(SysLoginLog::Result)
                    .to_owned(),
            )
            .await
    }
}

#[derive(DeriveIden)]
enum SysLoginLog {
    Table,
    Result,
    FailReason,
    CreatedAt,
}

#[derive(DeriveIden)]
enum SysOperationLog {
    Table,
    CreatedAt,
}
