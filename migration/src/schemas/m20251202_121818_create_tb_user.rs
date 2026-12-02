use super::m20240815_082808_create_enum_status::{Status, UserSource};
use sea_orm_migration::{prelude::*, schema::*, sea_orm::Iterable};

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .create_table(
                Table::create()
                    .table(TbUser::Table)
                    .if_not_exists()
                    .col(pk_auto(TbUser::Id)) // 自增主键
                    .col(string_len_null(TbUser::OpenId, 50)) // 微信 openid 或者其他平台的用户唯一标识
                    .col(string_len(TbUser::Username, 50)) // 用户名（允许重复，登录标识用邮箱/手机号）
                    .col(string_len(TbUser::Password, 100)) // 密码（加密存储）
                    .col(string_len_null(TbUser::Avatar, 255)) // 头像URL
                    .col(string_len_null(TbUser::Email, 255).unique_key()) // 邮箱
                    .col(string_len_null(TbUser::PhoneNumber, 20).unique_key()) // 手机号
                    .col(enumeration(TbUser::Status, "status", Status::iter()).default(Expr::value("enabled"))) // 用户状态
                    .col(enumeration(TbUser::Source, "user_source", UserSource::iter()).default(Expr::value("self_registered"))) // 来源: self_registered(自助注册), admin(后台代客创建)
                    .col(timestamp(TbUser::CreatedAt).default(Expr::current_timestamp()))
                    .col(timestamp(TbUser::UpdatedAt).default(Expr::current_timestamp()))
                    .col(timestamp_null(TbUser::LastLoginAt)) // 最后登录时间
                    .to_owned(),
            )
            .await?;

        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .drop_table(Table::drop().table(TbUser::Table).to_owned())
            .await
    }
}

#[derive(DeriveIden)]
pub enum TbUser {
    Table,
    Id,
    OpenId,
    Username,
    Password,
    Avatar,
    Email,
    PhoneNumber,
    Status,
    Source,
    CreatedAt,
    UpdatedAt,
    LastLoginAt,
}
