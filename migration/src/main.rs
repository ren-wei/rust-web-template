//! `rust-web-template-migrate`：数据库迁移工具（发布脚本重启前跑 `up`）
//!
//! `up` **自己实现**，不走 `cli::run_cli`：后者在 PostgreSQL 上把整次 run 的迁移包成一个事务，
//! 而「先加枚举值、后面的迁移再引用它」要求每条迁移各自提交（详见 `migration::up_all`）。
//! 裸调用（无子命令，`make run-migration` 走的就是它）等价于 `up`，同样走这条逐条提交的路径；
//! 其余子命令（`down` / `status` / `fresh` …）保持原样交给 CLI。

use sea_orm_migration::prelude::*;
use sea_orm_migration::sea_orm::{ConnectOptions, Database, DbErr};

#[async_std::main]
async fn main() {
    if matches!(std::env::args().nth(1).as_deref(), None | Some("up")) {
        // `up` 自己实现，因此不认 CLI 的 `--num <N>` / `-n <N>`：宁可明确报错，
        // 也不能让「只跑前 N 条」被静默忽略成「把待执行的都跑完」
        if let Some(extra) = std::env::args().nth(2) {
            eprintln!(
                "Error: `up` does not accept arguments (got `{extra}`); it always runs all pending migrations one by one"
            );
            std::process::exit(2);
        }
        if let Err(err) = up().await {
            eprintln!("Migration failed: {err}");
            std::process::exit(1);
        }
        return;
    }

    cli::run_cli(migration::Migrator).await;
}

/// 连接串只认 `DATABASE_URL`（与 `cli::run_cli` 一致；发布脚本与 Makefile 都走这个变量）
async fn up() -> Result<(), DbErr> {
    let url = std::env::var("DATABASE_URL").map_err(|_| {
        DbErr::Migration(
            "环境变量 DATABASE_URL 未设置（sqlx 语法：密码里的 '@' 不转义）".to_string(),
        )
    })?;
    // search_path 固定 `public`，与 `cli::run_cli` 的默认值一致
    let mut options = ConnectOptions::new(url);
    options.set_schema_search_path("public".to_owned());
    let db = Database::connect(options).await?;

    let result = migration::up_all(&db).await;
    let _ = db.close().await;
    result
}
