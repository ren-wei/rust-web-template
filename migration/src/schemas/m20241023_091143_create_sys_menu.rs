use sea_orm::Iterable;
use sea_orm_migration::{prelude::*, schema::*};

use super::m20240815_082808_create_enum_status::{MenuType, Status};

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .create_table(
                Table::create()
                    .table(SysMenu::Table)
                    .if_not_exists()
                    .col(pk_auto(SysMenu::Id))
                    .col(enumeration(
                        SysMenu::MenuType,
                        Alias::new("menu_type"),
                        MenuType::iter(),
                    ))
                    .col(string(SysMenu::MenuName))
                    .col(integer_null(SysMenu::IconType))
                    .col(string_null(SysMenu::Icon))
                    .col(string(SysMenu::RouteName).unique_key())
                    .col(string(SysMenu::RoutePath))
                    .col(string(SysMenu::Component))
                    .col(string_null(SysMenu::PathParam))
                    .col(enumeration(
                        SysMenu::Status,
                        Alias::new("status"),
                        Status::iter(),
                    ))
                    .col(string_null(SysMenu::ActiveMenu))
                    .col(boolean_null(SysMenu::HideInMenu))
                    .col(string(SysMenu::Pid))
                    .col(integer(SysMenu::Sequence))
                    .col(string_null(SysMenu::I18nKey))
                    .col(boolean_null(SysMenu::KeepAlive))
                    .col(boolean(SysMenu::Constant))
                    .col(string_null(SysMenu::Href))
                    .col(boolean_null(SysMenu::MultiTab))
                    .col(timestamp(SysMenu::CreatedAt).default(Expr::current_timestamp()))
                    .col(string(SysMenu::CreatedBy))
                    .col(timestamp_null(SysMenu::UpdatedAt))
                    .col(string_null(SysMenu::UpdatedBy))
                    .to_owned(),
            )
            .await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .drop_table(Table::drop().table(SysMenu::Table).to_owned())
            .await
    }
}

#[derive(DeriveIden)]
enum SysMenu {
    Table,
    Id,
    MenuType,
    MenuName,
    IconType,
    Icon,
    RouteName,
    RoutePath,
    Component,
    PathParam,
    Status,
    ActiveMenu,
    HideInMenu,
    Pid,
    Sequence,
    I18nKey,
    KeepAlive,
    Constant,
    Href,
    MultiTab,
    CreatedAt,
    CreatedBy,
    UpdatedAt,
    UpdatedBy,
}
