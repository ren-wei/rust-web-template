use sea_orm::EnumIter;
use sea_orm_migration::{
    prelude::{sea_query::extension::postgres::Type, *},
    sea_orm::{ConnectionTrait, DbBackend},
};

#[derive(DeriveMigrationName)]
pub struct Migration;

/// 模板内置的数据库枚举
///
/// 规矩：**一个枚举一个 `Type::create()`，都放进这条「枚举类型」迁移里**（新模块要加枚举就往下追加）。
/// 把枚举建在业务表之前，后面的建表迁移才能直接 `enumeration(...)` 引用它。
///
/// 需要「先提交、后引用」的场景（给已有枚举 `ALTER TYPE ... ADD VALUE`，再拿新值建索引谓词）
/// 另起一条迁移，不要挤进同一个事务——见 `lib.rs` 顶部说明。
#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        let db = manager.get_connection();

        match db.get_database_backend() {
            DbBackend::MySql | DbBackend::Sqlite => {},
            DbBackend::Postgres => {
                // Create status enum
                manager
                    .create_type(
                        Type::create()
                            .as_enum(Alias::new("status"))
                            .values([Status::Enabled, Status::Disabled, Status::Banned])
                            .to_owned(),
                    )
                    .await?;

                // Create menu_type enum
                manager
                    .create_type(
                        Type::create()
                            .as_enum(Alias::new("menu_type"))
                            .values([MenuType::Directory, MenuType::Menu])
                            .to_owned(),
                    )
                    .await?;

                // Create user_source enum
                // 说明: 值用 self_registered 而不是 self——`self` 是 Rust 关键字，
                //       sea-orm-codegen 无法为它生成合法的枚举变体名（make generate-entity 会产出无法编译的代码）
                manager
                    .create_type(
                        Type::create()
                            .as_enum(Alias::new("user_source"))
                            .values([UserSource::SelfRegistered, UserSource::Admin])
                            .to_owned(),
                    )
                    .await?;
            },
        }

        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        let db = manager.get_connection();

        match db.get_database_backend() {
            DbBackend::MySql | DbBackend::Sqlite => {},
            DbBackend::Postgres => {
                // Drop user_source enum
                manager
                    .drop_type(Type::drop().name(Alias::new("user_source")).to_owned())
                    .await?;
                // Drop menu_type enum
                manager
                    .drop_type(Type::drop().name(Alias::new("menu_type")).to_owned())
                    .await?;
                // Drop status enum
                manager
                    .drop_type(Type::drop().name(Alias::new("status")).to_owned())
                    .await?;
            },
        }

        Ok(())
    }
}

#[derive(DeriveIden, EnumIter)]
pub enum Status {
    #[sea_orm(iden = "status")]
    Enum,
    #[sea_orm(iden = "enabled")]
    Enabled,
    #[sea_orm(iden = "disabled")]
    Disabled,
    #[sea_orm(iden = "banned")]
    Banned,
}

#[derive(DeriveIden, EnumIter)]
pub enum MenuType {
    #[sea_orm(iden = "menu_type")]
    Enum,
    #[sea_orm(iden = "directory")]
    Directory,
    #[sea_orm(iden = "menu")]
    Menu,
}

#[derive(DeriveIden, EnumIter)]
pub enum UserSource {
    #[sea_orm(iden = "user_source")]
    Enum,
    #[sea_orm(iden = "self_registered")]
    SelfRegistered,
    #[sea_orm(iden = "admin")]
    Admin,
}
