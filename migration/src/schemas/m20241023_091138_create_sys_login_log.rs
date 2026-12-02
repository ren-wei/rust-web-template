use sea_orm_migration::{prelude::*, schema::*};

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .create_table(
                Table::create()
                    .table(SysLoginLog::Table)
                    .if_not_exists()
                    .col(pk_auto(SysLoginLog::Id))
                    .col(string(SysLoginLog::UserId))
                    .col(string(SysLoginLog::Username))
                    .col(string(SysLoginLog::Domain))
                    .col(timestamp(SysLoginLog::LoginTime))
                    .col(string(SysLoginLog::Ip))
                    .col(integer_null(SysLoginLog::Port))
                    .col(string(SysLoginLog::Address))
                    .col(string(SysLoginLog::UserAgent))
                    .col(string(SysLoginLog::RequestId))
                    .col(string(SysLoginLog::Type))
                    .col(timestamp(SysLoginLog::CreatedAt).default(Expr::current_timestamp()))
                    .col(string(SysLoginLog::CreatedBy))
                    .to_owned(),
            )
            .await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .drop_table(Table::drop().table(SysLoginLog::Table).to_owned())
            .await
    }
}

#[derive(DeriveIden)]
enum SysLoginLog {
    Table,
    Id,
    UserId,
    Username,
    Domain,
    LoginTime,
    Ip,
    Port,
    Address,
    UserAgent,
    RequestId,
    Type,
    CreatedAt,
    CreatedBy,
}
