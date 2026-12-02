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
                    .table(SysAccessKey::Table)
                    .if_not_exists()
                    .col(pk_auto(SysAccessKey::Id))
                    .col(string(SysAccessKey::Domain))
                    .col(string(SysAccessKey::AccessKeyId).unique_key())
                    .col(string(SysAccessKey::AccessKeySecret).unique_key())
                    .col(enumeration(
                        SysAccessKey::Status,
                        Alias::new("status"),
                        Status::iter(),
                    ))
                    .col(string_null(SysAccessKey::Description))
                    .col(timestamp(SysAccessKey::CreatedAt).default(Expr::current_timestamp()))
                    .col(string(SysAccessKey::CreatedBy))
                    .to_owned(),
            )
            .await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .drop_table(Table::drop().table(SysAccessKey::Table).to_owned())
            .await
    }
}

#[derive(DeriveIden)]
enum SysAccessKey {
    Table,
    Id,
    Domain,
    AccessKeyId,
    AccessKeySecret,
    Status,
    Description,
    CreatedAt,
    CreatedBy,
}
