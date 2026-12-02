use sea_orm_migration::{prelude::*, schema::*};

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .create_table(
                Table::create()
                    .table(SysTokens::Table)
                    .if_not_exists()
                    .col(pk_auto(SysTokens::Id))
                    .col(string(SysTokens::AccessToken))
                    .col(string(SysTokens::RefreshToken))
                    .col(string(SysTokens::Status))
                    .col(string(SysTokens::UserId))
                    .col(string(SysTokens::Username))
                    .col(string(SysTokens::Domain))
                    .col(timestamp(SysTokens::LoginTime))
                    .col(string(SysTokens::Ip))
                    .col(integer_null(SysTokens::Port))
                    .col(string(SysTokens::Address))
                    .col(string(SysTokens::UserAgent))
                    .col(string(SysTokens::RequestId))
                    .col(string(SysTokens::Type))
                    .col(timestamp(SysTokens::CreatedAt).default(Expr::current_timestamp()))
                    .col(string(SysTokens::CreatedBy))
                    .to_owned(),
            )
            .await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .drop_table(Table::drop().table(SysTokens::Table).to_owned())
            .await
    }
}

#[derive(DeriveIden)]
enum SysTokens {
    Table,
    Id,
    AccessToken,
    RefreshToken,
    Status,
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
