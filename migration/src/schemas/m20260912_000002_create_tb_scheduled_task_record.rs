use sea_orm_migration::{prelude::*, schema::*};

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .create_table(
                Table::create()
                    .table(TbScheduledTaskRecord::Table)
                    .if_not_exists()
                    .col(pk_auto(TbScheduledTaskRecord::Id))
                    .col(string_len(TbScheduledTaskRecord::TaskName, 100))
                    .col(timestamp(TbScheduledTaskRecord::StartedAt))
                    .col(timestamp(TbScheduledTaskRecord::CompletedAt))
                    .col(big_integer(TbScheduledTaskRecord::DurationMs))
                    .col(string_len(TbScheduledTaskRecord::Status, 20))
                    .col(string_len_null(TbScheduledTaskRecord::ErrorMessage, 1000))
                    .col(
                        timestamp(TbScheduledTaskRecord::CreatedAt)
                            .default(Expr::current_timestamp()),
                    )
                    .to_owned(),
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .if_not_exists()
                    .name("idx_tb_scheduled_task_record_started_at")
                    .table(TbScheduledTaskRecord::Table)
                    .col(TbScheduledTaskRecord::StartedAt)
                    .to_owned(),
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .if_not_exists()
                    .name("idx_tb_scheduled_task_record_task_name_started_at")
                    .table(TbScheduledTaskRecord::Table)
                    .col(TbScheduledTaskRecord::TaskName)
                    .col(TbScheduledTaskRecord::StartedAt)
                    .to_owned(),
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .if_not_exists()
                    .name("idx_tb_scheduled_task_record_status")
                    .table(TbScheduledTaskRecord::Table)
                    .col(TbScheduledTaskRecord::Status)
                    .to_owned(),
            )
            .await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .drop_table(Table::drop().table(TbScheduledTaskRecord::Table).to_owned())
            .await
    }
}

#[derive(DeriveIden)]
pub enum TbScheduledTaskRecord {
    Table,
    Id,
    TaskName,
    StartedAt,
    CompletedAt,
    DurationMs,
    Status,
    ErrorMessage,
    CreatedAt,
}
