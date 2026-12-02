// 为定时任务执行记录补充「本轮统计指标」列：各任务自报的处理量/失败数等计数，
// JSONB 键名沿用各服务 Summary 结构字段（snake_case）。
// 已执行 `make migrate-up` + `make generate-entity`，生成实体与本文件、`migration/src/tb.sql` 一致。
use sea_orm_migration::{prelude::*, schema::*};

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        // expand/contract：可空新列，旧二进制不写入该列也能继续运行
        manager
            .alter_table(
                Table::alter()
                    .table(TbScheduledTaskRecord::Table)
                    .add_column(json_binary_null(TbScheduledTaskRecord::Metrics))
                    .to_owned(),
            )
            .await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .alter_table(
                Table::alter()
                    .table(TbScheduledTaskRecord::Table)
                    .drop_column(TbScheduledTaskRecord::Metrics)
                    .to_owned(),
            )
            .await
    }
}

#[derive(DeriveIden)]
enum TbScheduledTaskRecord {
    Table,
    Metrics,
}
