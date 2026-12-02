use sea_orm::Iterable;
use sea_orm_migration::{prelude::*, schema::*};

use super::m20240815_082808_create_enum_status::Status;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        // 创建表
        manager
            .create_table(
                Table::create()
                    .table(SysUser::Table)
                    .if_not_exists()
                    .col(pk_auto(SysUser::Id))
                    .col(string_uniq(SysUser::Username).comment("用户名"))
                    .col(string(SysUser::Password).comment("密码"))
                    .col(string(SysUser::Domain).comment("域"))
                    .col(boolean(SysUser::BuiltIn).comment("是否内置"))
                    .col(string_null(SysUser::Avatar).comment("头像"))
                    .col(string_null(SysUser::Email).unique_key().comment("邮箱"))
                    .col(
                        string_null(SysUser::PhoneNumber)
                            .unique_key()
                            .comment("手机号"),
                    )
                    .col(string(SysUser::NickName).comment("昵称"))
                    .col(
                        enumeration(SysUser::Status, Alias::new("status"), Status::iter())
                            .comment("用户状态"),
                    )
                    .col(
                        timestamp(SysUser::CreatedAt)
                            .default(Expr::current_timestamp())
                            .comment("创建时间"),
                    )
                    .col(string(SysUser::CreatedBy))
                    .col(timestamp_null(SysUser::UpdatedAt))
                    .col(string_null(SysUser::UpdatedBy))
                    .to_owned(),
            )
            .await?;

        // 创建索引
        manager
            .create_index(
                Index::create()
                    .table(SysUser::Table)
                    .name("idx_sys_user_domain_id")
                    .col(SysUser::Domain)
                    .to_owned(),
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .table(SysUser::Table)
                    .name("idx_sys_user_username")
                    .col(SysUser::Username)
                    .unique()
                    .to_owned(),
            )
            .await?;

        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .drop_table(Table::drop().table(SysUser::Table).to_owned())
            .await
    }
}

#[derive(DeriveIden)]
pub enum SysUser {
    Table,
    Id,
    Username,
    Password,
    Domain,
    BuiltIn,
    Avatar,
    Email,
    PhoneNumber,
    NickName,
    Status,
    CreatedAt,
    CreatedBy,
    UpdatedAt,
    UpdatedBy,
}
