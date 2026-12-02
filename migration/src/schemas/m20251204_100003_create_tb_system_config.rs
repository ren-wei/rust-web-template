use sea_orm_migration::{prelude::*, schema::*};

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .create_table(
                Table::create()
                    .table(TbSystemConfig::Table)
                    .if_not_exists()
                    .col(pk_auto(TbSystemConfig::Id))
                    .col(string_len(TbSystemConfig::ConfigKey, 100).unique_key())
                    .col(text(TbSystemConfig::ConfigValue))
                    .col(string_len_null(TbSystemConfig::Description, 255))
                    .col(boolean(TbSystemConfig::IsActive).default(true))
                    .col(timestamp(TbSystemConfig::CreatedAt).default(Expr::current_timestamp()))
                    .col(timestamp(TbSystemConfig::UpdatedAt).default(Expr::current_timestamp()))
                    .to_owned(),
            )
            .await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .drop_table(Table::drop().table(TbSystemConfig::Table).to_owned())
            .await
    }
}

#[derive(DeriveIden)]
pub enum TbSystemConfig {
    Table,
    Id,
    ConfigKey,
    ConfigValue,
    Description,
    IsActive,
    CreatedAt,
    UpdatedAt,
}
