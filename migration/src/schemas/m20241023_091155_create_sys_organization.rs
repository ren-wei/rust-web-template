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
                    .table(SysOrganization::Table)
                    .if_not_exists()
                    .col(pk_auto(SysOrganization::Id))
                    .col(string(SysOrganization::Code).unique_key())
                    .col(string(SysOrganization::Name))
                    .col(string_null(SysOrganization::Description))
                    .col(string(SysOrganization::Pid))
                    .col(enumeration(
                        SysOrganization::Status,
                        Alias::new("status"),
                        Status::iter(),
                    ))
                    .col(timestamp(SysOrganization::CreatedAt).default(Expr::current_timestamp()))
                    .col(string(SysOrganization::CreatedBy))
                    .col(timestamp_null(SysOrganization::UpdatedAt))
                    .col(string_null(SysOrganization::UpdatedBy))
                    .to_owned(),
            )
            .await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .drop_table(Table::drop().table(SysOrganization::Table).to_owned())
            .await
    }
}

#[derive(DeriveIden)]
enum SysOrganization {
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
