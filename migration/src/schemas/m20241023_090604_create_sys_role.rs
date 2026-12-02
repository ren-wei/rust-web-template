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
                    .table(SysRole::Table)
                    .if_not_exists()
                    .col(pk_auto(SysRole::Id))
                    .col(string(SysRole::Code).unique_key())
                    .col(string(SysRole::Name))
                    .col(string_null(SysRole::Description))
                    .col(string(SysRole::Pid))
                    .col(enumeration(
                        SysRole::Status,
                        Alias::new("status"),
                        Status::iter(),
                    ))
                    .col(timestamp(SysRole::CreatedAt).default(Expr::current_timestamp()))
                    .col(string(SysRole::CreatedBy))
                    .col(timestamp_null(SysRole::UpdatedAt))
                    .col(string_null(SysRole::UpdatedBy))
                    .to_owned(),
            )
            .await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .drop_table(Table::drop().table(SysRole::Table).to_owned())
            .await
    }
}

#[derive(DeriveIden)]
enum SysRole {
    Table,
    Id,
    Code,
    Name,
    Description,
    Pid,
    Status,
    CreatedAt,
    CreatedBy,
    UpdatedAt,
    UpdatedBy,
}
