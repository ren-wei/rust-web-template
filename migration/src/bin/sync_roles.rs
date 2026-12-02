//! 以超级用户执行 `roles.sql`（角色 / 授权 / RLS 的唯一来源）
//!
//! 这是 `make sync-roles` 在**本机 docker 不可用**（例如 WSL 里连不上 Docker Desktop、
//! 或没装 psql）时的执行路径：直连数据库，把整份脚本作为一次简单查询提交——
//! 与 `psql -1 -v ON_ERROR_STOP=1` 语义一致：单事务，任何一句出错整体回滚。
//!
//! 用法：
//! ```bash
//! DATABASE_URL='postgres://root:root@example.com@localhost:5432/rust_web_template' \
//!   cargo run -p migration --bin sync-roles            # 执行 migration/src/roles.sql
//!
//! DATABASE_URL='...' cargo run -p migration --bin sync-roles -- --file /tmp/other.sql
//! ```
//!
//! 注意连接串是 **sqlx 语法**：密码里的 `@` 不转义（psql/libpq 需要写成 `%40`）。
//! 前置条件由脚本自己检查：连接角色是超级用户，且集群里角色 `root` 也是超级用户
//! （依赖容器由 compose.yaml 的 `POSTGRES_USER=root` 初始化）。

use std::path::PathBuf;
use std::process::ExitCode;

use sea_orm_migration::sea_orm::{ConnectionTrait, Database, sqlx};

#[tokio::main]
async fn main() -> ExitCode {
    match run().await {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("[sync-roles] {message}");
            ExitCode::FAILURE
        },
    }
}

async fn run() -> Result<(), String> {
    let file = parse_args()?;
    let url = std::env::var("DATABASE_URL").map_err(|_| {
        "缺少 DATABASE_URL（超级用户连接串，sqlx 语法：密码里的 '@' 不转义）".to_string()
    })?;

    let sql =
        std::fs::read_to_string(&file).map_err(|e| format!("读取 {} 失败: {e}", file.display()))?;

    let connection = Database::connect(&url)
        .await
        .map_err(|e| format!("连接数据库失败: {e}"))?;

    // 整份脚本一次提交：DO 块里的分号不会把语句切断，出错时数据库整体回滚
    sqlx::raw_sql(&sql)
        .execute(connection.get_postgres_connection_pool())
        .await
        .map_err(|e| format!("执行 {} 失败: {e}", file.display()))?;

    let policies = scalar(
        &connection,
        "SELECT count(*)::bigint AS v FROM pg_policies WHERE schemaname = 'public'",
    )
    .await?;
    let rls_tables = scalar(
        &connection,
        "SELECT count(*)::bigint AS v FROM pg_class c JOIN pg_namespace n ON n.oid = c.relnamespace \
         WHERE n.nspname = 'public' AND c.relkind = 'r' AND c.relrowsecurity",
    )
    .await?;

    println!(
        "[sync-roles] applied {} ({} bytes): {rls_tables} tables and {policies} policies under public now use RLS",
        file.display(),
        sql.len()
    );

    let _ = connection.close().await;
    Ok(())
}

fn parse_args() -> Result<PathBuf, String> {
    let mut file = None;
    let mut args = std::env::args().skip(1);

    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--file" => {
                file = Some(PathBuf::from(args.next().ok_or("--file 后面要跟路径")?));
            },
            "--help" | "-h" => {
                println!(
                    "Usage: sync-roles [--file <sql file>] (connection string from DATABASE_URL)"
                );
                std::process::exit(0);
            },
            other => return Err(format!("未知参数: {other}")),
        }
    }

    Ok(file.unwrap_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("src/roles.sql")))
}

async fn scalar(
    connection: &sea_orm_migration::sea_orm::DatabaseConnection,
    sql: &str,
) -> Result<i64, String> {
    let row = connection
        .query_one(sea_orm_migration::sea_orm::Statement::from_string(
            sea_orm_migration::sea_orm::DbBackend::Postgres,
            sql.to_string(),
        ))
        .await
        .map_err(|e| format!("统计失败: {e}"))?
        .ok_or_else(|| "统计无返回行".to_string())?;

    row.try_get::<i64>("", "v")
        .map_err(|e| format!("读取统计结果失败: {e}"))
}
