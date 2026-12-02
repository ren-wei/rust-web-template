//! 迁移集与执行入口
//!
//! **执行方式：一条迁移一个事务**（[`up_all`]），不是「整次 run 共用一个事务」。
//!
//! 这条规矩来自 PostgreSQL 自己：`ALTER TYPE ... ADD VALUE` 加出来的枚举值**在同一事务里不能用**
//! （`ERROR: unsafe use of new value "..." of enum type ...`），`CREATE INDEX CONCURRENTLY`
//! 更是禁止进事务。所以要「先提交、后引用」的 DDL 就这么写：
//!
//! - 加枚举值一条迁移，**引用这个新值**的 DDL（部分索引谓词、`CONCURRENTLY` 索引 …）放下一条——
//!   两条各自提交，第二条才用得上新值；
//! - 反过来，把「加值」和「用值」写进同一次 `up` 会直接报上面的错，整次迁移中止。
//!
//! 因此 `up` 不经过 `sea_orm_migration::cli`，而是 [`up_all`]（见 `src/main.rs`）；
//! 集成测试建模板库也走同一个函数（`server/it/src/harness/db.rs`）。
pub use sea_orm_migration::prelude::*;

mod datas;
mod schemas;

pub struct Migrator;

#[async_trait::async_trait]
impl MigratorTrait for Migrator {
    fn migrations() -> Vec<Box<dyn MigrationTrait>> {
        vec![
            // 架构迁移 - 枚举类型
            Box::new(schemas::m20240815_082808_create_enum_status::Migration),
            // 架构迁移 - 系统表
            Box::new(schemas::m20240815_082854_create_sys_user::Migration),
            Box::new(schemas::m20241023_091143_create_sys_menu::Migration),
            Box::new(schemas::m20241023_091155_create_sys_organization::Migration),
            Box::new(schemas::m20241023_091109_create_sys_access_key::Migration),
            Box::new(schemas::m20241023_091115_create_sys_domain::Migration),
            Box::new(schemas::m20241023_091132_create_sys_endpoint::Migration),
            Box::new(schemas::m20241023_091138_create_sys_login_log::Migration),
            Box::new(schemas::m20241023_091149_create_sys_operation_log::Migration),
            Box::new(schemas::m20241023_090604_create_sys_role::Migration),
            Box::new(schemas::m20241023_091204_create_sys_tokens::Migration),
            Box::new(schemas::m20241023_091210_create_sys_user_role::Migration),
            Box::new(schemas::m20241023_091159_create_sys_role_menu::Migration),
            // 数据迁移 - 系统表初始数据
            Box::new(datas::m20241023_102950_insert_sys_domain::Migration),
            Box::new(datas::m20241024_033005_insert_sys_user::Migration),
            Box::new(datas::m20241024_034526_insert_sys_role::Migration),
            Box::new(datas::m20241024_034744_insert_sys_menu::Migration),
            Box::new(datas::m20241024_033933_insert_sys_user_role::Migration),
            Box::new(datas::m20241024_034305_insert_sys_role_menu::Migration),
            Box::new(datas::m20241024_082926_insert_casbin_rule::Migration),
            // 架构迁移 - 业务表
            // 模板只保留账号、系统配置与定时任务记录三张通用业务表，
            // 新模块的建表迁移追加在这里，并按「建表 -> 种子 -> 策略」的顺序排列
            Box::new(schemas::m20251202_121818_create_tb_user::Migration),
            Box::new(schemas::m20251204_100003_create_tb_system_config::Migration),
            Box::new(schemas::m20260912_000002_create_tb_scheduled_task_record::Migration),
            // 架构迁移 - 审计日志补充结果字段与时间索引
            Box::new(schemas::m20260911_000009_improve_audit_log_tables::Migration),
            // 架构迁移 - 账号表调整（注销流程字段）
            Box::new(schemas::m20261027_000001_add_account_deletion_fields::Migration),
            // 架构迁移 - 定时任务执行记录补充运行指标
            Box::new(schemas::m20261130_000001_add_metrics_to_scheduled_task_record::Migration),
            // 数据迁移 - 后台接口 Casbin 策略与当前路由对齐
            Box::new(datas::m20260909_000001_sync_super_admin_endpoint_policies::Migration),
            Box::new(datas::m20260909_000002_sync_customer_route_super_admin_policies::Migration),
            Box::new(datas::m20260911_000011_sync_audit_log_route_policies::Migration),
            Box::new(datas::m20260912_000003_sync_scheduled_task_route_policies::Migration),
            Box::new(datas::m20260912_000004_sync_dashboard_route_policies::Migration),
            Box::new(datas::m20260921_000003_sync_system_config_route_policies::Migration),
            Box::new(datas::m20261007_000001_sync_system_log_route_policies::Migration),
            // 数据迁移 - 对齐审计相关表的自增序列（历史显式写 id 导致序列滞后）
            Box::new(datas::m20260911_000010_resync_audit_serial_sequences::Migration),
            // 数据迁移 - 同步内置菜单中文名称
            Box::new(datas::m20260911_000012_sync_builtin_menu_names::Migration),
            // 数据迁移 - 菜单写接口下线（菜单条目只由迁移维护）
            Box::new(datas::m20261016_000001_drop_menu_write_route_policies::Migration),
        ]
    }
}
/// 逐条提交地应用全部待执行迁移（`rust-web-template-migrate up` 与集成测试建模板库都走它）
///
/// 为什么不用 `Migrator::up(db, None)`：sea-orm-migration 在 PostgreSQL 上把**整次 run 的所有迁移**
/// 包进一个事务（crate 私有函数 `exec_with_connection`），于是「单独一个迁移先加枚举值」这套写法
/// 并不成立——值还没提交就被后面的迁移引用，PG 直接报 `unsafe use of new value`。
/// 逐条 `up(Some(1))` 让每条迁移各自一个事务，前一条提交后后一条才用得上它新加的值。
///
/// 代价：中途失败时**已提交的那些不会回滚**（版本号已各自写进 `seaql_migrations`），
/// 重跑 `up` 从断点继续——与 Flyway / Alembic 的行为一致；`AGENTS.md` 的「向前兼容」因此是硬要求，
/// 断在中间也不许让在跑的老二进制读不懂库。
pub async fn up_all(db: &sea_orm::DatabaseConnection) -> Result<(), DbErr> {
    let total = Migrator::migrations().len();
    // 正常每轮少一条待执行迁移；上限兜底，防止「迁移文件互相依赖」时死循环
    for _ in 0..=total {
        let pending = Migrator::get_pending_migrations(db).await?;
        let Some(next) = pending.first() else {
            return Ok(());
        };
        println!(
            "Applying migration {} ({} pending)",
            next.name(),
            pending.len()
        );
        Migrator::up(db, Some(1)).await?;
    }
    Err(DbErr::Migration(
        "迁移未收敛：仍有待执行迁移，请检查迁移文件之间的依赖".to_string(),
    ))
}
