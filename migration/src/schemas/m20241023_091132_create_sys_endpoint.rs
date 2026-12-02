use sea_orm_migration::{prelude::*, schema::*};

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .create_table(
                Table::create()
                    .table(SysEndpoint::Table)
                    .if_not_exists()
                    .col(string(SysEndpoint::Id).primary_key())
                    .col(string(SysEndpoint::Path))
                    .col(string(SysEndpoint::Method))
                    .col(string(SysEndpoint::Action))
                    .col(string(SysEndpoint::Resource))
                    .col(string(SysEndpoint::Controller))
                    .col(string_null(SysEndpoint::Summary))
                    .col(timestamp(SysEndpoint::CreatedAt).default(Expr::current_timestamp()))
                    .col(timestamp_null(SysEndpoint::UpdatedAt))
                    .to_owned(),
            )
            .await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .drop_table(Table::drop().table(SysEndpoint::Table).to_owned())
            .await
    }
}

#[derive(DeriveIden)]
enum SysEndpoint {
    Table,
    Id,
    Path,
    Method,
    Action,
    Resource,
    Controller,
    Summary,
    CreatedAt,
    UpdatedAt,
}
