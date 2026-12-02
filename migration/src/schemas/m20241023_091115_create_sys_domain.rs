use sea_orm::Iterable;
use sea_orm_migration::{prelude::*, schema::*};

use super::m20240815_082808_create_enum_status::Status;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .create_table(
                Table::create()
                    .table(SysDomain::Table)
                    .if_not_exists()
                    .col(pk_auto(SysDomain::Id))
                    .col(string(SysDomain::Code).unique_key())
                    .col(string(SysDomain::Name))
                    .col(string_null(SysDomain::Description))
                    .col(enumeration(
                        SysDomain::Status,
                        Alias::new("status"),
                        Status::iter(),
                    ))
                    .col(timestamp(SysDomain::CreatedAt).default(Expr::current_timestamp()))
                    .col(string(SysDomain::CreatedBy))
                    .col(timestamp_null(SysDomain::UpdatedAt))
                    .col(string_null(SysDomain::UpdatedBy))
                    .to_owned(),
            )
            .await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .drop_table(Table::drop().table(SysDomain::Table).to_owned())
            .await
    }
}

#[derive(DeriveIden)]
enum SysDomain {
    Table,
    Id,
    Code,
    Name,
    Description,
    Status,
    CreatedAt,
    CreatedBy,
    UpdatedAt,
    UpdatedBy,
}
