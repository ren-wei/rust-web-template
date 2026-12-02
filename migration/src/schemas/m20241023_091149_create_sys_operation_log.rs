use sea_orm_migration::{prelude::*, schema::*};

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .create_table(
                Table::create()
                    .table(SysOperationLog::Table)
                    .if_not_exists()
                    .col(pk_auto(SysOperationLog::Id))
                    .col(string(SysOperationLog::UserId))
                    .col(string(SysOperationLog::Username))
                    .col(string(SysOperationLog::Domain))
                    .col(string(SysOperationLog::ModuleName))
                    .col(string(SysOperationLog::Description))
                    .col(string(SysOperationLog::RequestId))
                    .col(string(SysOperationLog::Method))
                    .col(string(SysOperationLog::Url))
                    .col(string(SysOperationLog::Ip))
                    .col(string_null(SysOperationLog::UserAgent))
                    .col(json_binary_null(SysOperationLog::Params))
                    .col(json_binary_null(SysOperationLog::Body))
                    .col(json_binary_null(SysOperationLog::Response))
                    .col(timestamp(SysOperationLog::StartTime))
                    .col(timestamp(SysOperationLog::EndTime))
                    .col(integer(SysOperationLog::Duration))
                    .col(timestamp(SysOperationLog::CreatedAt).default(Expr::current_timestamp()))
                    .to_owned(),
            )
            .await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .drop_table(Table::drop().table(SysOperationLog::Table).to_owned())
            .await
    }
}

#[derive(DeriveIden)]
enum SysOperationLog {
    Table,
    Id,
    UserId,
    Username,
    Domain,
    ModuleName,
    Description,
    RequestId,
    Method,
    Url,
    Ip,
    UserAgent,
    Params,
    Body,
    Response,
    StartTime,
    EndTime,
    Duration,
    CreatedAt,
}
