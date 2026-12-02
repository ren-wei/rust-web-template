//! 测试库准备：模板库克隆 + SQL 辅助
//!
//! 每个测试二进制用一套独立库 `<prefix>_<pid>`，从模板库克隆而来，互不干扰。
//! 模板库由本模块自举：建库 → 跑全量迁移 → 应用 `migration/src/roles.sql`。
//! 角色/RLS/授权只在 `roles.sql` 里定义，测试库必须与它完全一致，
//! 否则 admin 连接会被 RLS 静默过滤成空结果（见 `server/service/tests/rls_guard.rs` 的说明）。
//!
//! 建模板与克隆全程被一把 PostgreSQL 会话级咨询锁串行化，因此多个测试二进制可以并行启动。
//! 角色/授权脚本不是迁移，所以额外用内容指纹判断模板库是否落后：只比迁移数或策略数
//! 会漏掉「新增/改写一条策略」这类改动，模板库会停在旧 RLS 上让用例报出空结果。

use std::hash::{Hash, Hasher};
use std::sync::OnceLock;
use std::time::Duration;

use migration::{Migrator, MigratorTrait};
use sea_orm::{
    ConnectOptions, ConnectionTrait, Database, DatabaseConnection, DbBackend, DbErr, QueryResult,
    Statement,
};

/// 建模板 / 克隆期间的全局咨询锁 key
const BUILD_LOCK: &str = "rt_it:build";

/// 进程正常退出时要删除的测试库。
///
/// 测试进程结束后再删库，避免只依赖下一次 `cargo test` 启动时扫尾；异常退出
/// （SIGKILL、OOM 等）仍由 [`cleanup_stale_databases`] 在下次启动时回收。
#[cfg(unix)]
struct ExitCleanupSpec {
    superuser_url: String,
    database: String,
}

#[cfg(unix)]
static EXIT_CLEANUP: OnceLock<ExitCleanupSpec> = OnceLock::new();

/// 一次 `prepare` 的产物
pub(crate) struct Prepared {
    /// 本次运行使用的库名
    pub database: String,
    /// 指向该库的 root 连接：用例用它准备数据、断言落库结果
    pub root: DatabaseConnection,
    /// 维护库连接，进程存活期间持有 `rt_it:db:<database>` 咨询锁。
    /// 别的进程清理残留测试库时先 try 这把锁，拿不到就说明库还有人用。
    pub guard: DatabaseConnection,
}

/// 连接数据库（测试用的保守参数：短超时、静默 SQL 日志）
pub(crate) async fn connect(url: &str) -> Result<DatabaseConnection, DbErr> {
    let mut options = ConnectOptions::new(url.to_string());
    options
        .max_connections(5)
        .min_connections(0)
        .connect_timeout(Duration::from_secs(5))
        // 尽量长：维护连接上挂着咨询锁，被回收就等于放锁
        .idle_timeout(Duration::from_secs(1800))
        .sqlx_logging(false);

    match tokio::time::timeout(Duration::from_secs(10), Database::connect(options)).await {
        Ok(result) => result,
        Err(_) => Err(DbErr::Custom(format!("连接超时（10s）: {url}"))),
    }
}

/// 把连接串里的库名换成 `database`（保留用户/密码/主机/端口）
pub(crate) fn with_database(url: &str, database: &str) -> String {
    match url.rfind('/') {
        Some(index) => format!("{}/{}", &url[..index], database),
        None => format!("{url}/{database}"),
    }
}

/// 从连接串里取出库名
pub(crate) fn database_name(url: &str) -> String {
    url.rsplit('/').next().unwrap_or_default().to_string()
}

/// 连通性预检：连不上就让集成测试直接失败。
///
/// 必须在 `init_database_connections()` 之前调用——初始化失败的连接池会一直空着，
/// 用例只会看到莫名其妙的「表不存在」，而不是「依赖没起」。
pub(crate) async fn probe(root_url: &str) -> Result<(), String> {
    let maintenance = with_database(root_url, "postgres");
    let conn = connect(&maintenance)
        .await
        .map_err(|e| format!("连接 {maintenance} 失败: {e}"))?;
    let _ = conn.close().await;
    Ok(())
}

/// 准备本次运行的独立测试库，返回指向它的 root 连接
pub(crate) async fn prepare(
    root_url: &str,
    template: &str,
    prefix: &str,
    target: &str,
    rebuild_template: bool,
) -> Result<Prepared, String> {
    let maintenance_url = with_database(root_url, "postgres");
    let guard = connect(&maintenance_url)
        .await
        .map_err(|e| format!("连接 {maintenance_url} 失败: {e}"))?;

    exec(&guard, &advisory_lock(BUILD_LOCK)).await?;
    // 上一次运行异常退出时可能留下未被咨询锁占用的测试库；这里一次性回收。
    if let Err(err) = cleanup_stale_databases(&guard, prefix, template).await {
        eprintln!("[it] failed to clean stale test databases: {err}");
    }
    register_exit_cleanup(root_url, target);
    let outcome = build_and_clone(&guard, root_url, template, target, rebuild_template).await;
    // 成败都要放锁，否则后面启动的测试二进制会一直等
    let _ = exec(&guard, &advisory_unlock(BUILD_LOCK)).await;

    let root = outcome?;
    Ok(Prepared {
        database: target.to_string(),
        root,
        guard,
    })
}

/// 删除 `<prefix>_<pid>` 形式的残留测试库；被咨询锁占用的库说明仍有进程在用，跳过。
async fn cleanup_stale_databases(
    guard: &DatabaseConnection,
    prefix: &str,
    template: &str,
) -> Result<usize, String> {
    if keep_test_database() {
        return Ok(0);
    }

    let rows = guard
        .query_all(Statement::from_string(
            DbBackend::Postgres,
            "SELECT datname AS v FROM pg_database ORDER BY datname".to_string(),
        ))
        .await
        .map_err(|e| format!("查询测试库列表失败: {e}"))?;
    let database_prefix = format!("{prefix}_");

    let mut dropped = 0;
    for row in rows {
        let name = row
            .try_get::<String>("", "v")
            .map_err(|e| format!("读取测试库名失败: {e}"))?;
        if name == template || !is_test_run_database(&name, &database_prefix) {
            continue;
        }

        let lock_key = db_lock_key(&name);
        let acquired = guard
            .query_one(Statement::from_string(
                DbBackend::Postgres,
                format!(
                    "SELECT pg_try_advisory_lock(hashtextextended('{}', 0)) AS v",
                    escape_sql_literal(&lock_key)
                ),
            ))
            .await
            .map_err(|e| format!("检查测试库咨询锁失败: {e}"))?
            .ok_or_else(|| format!("检查测试库咨询锁无返回行: {name}"))?
            .try_get::<bool>("", "v")
            .map_err(|e| format!("读取测试库咨询锁结果失败: {e}"))?;
        if !acquired {
            continue;
        }

        let drop_result = drop_database(guard, &name).await;
        let _ = exec(guard, &advisory_unlock(&lock_key)).await;
        drop_result?;
        dropped += 1;
    }

    if dropped > 0 {
        eprintln!("[it] dropped {dropped} stale test database(s)");
    }
    Ok(dropped)
}

/// 只回收 `<prefix>_<pid>` 这种本次运行库，避免误删 `_upgrade` 等临时 scratch 库。
fn is_test_run_database(name: &str, database_prefix: &str) -> bool {
    name.strip_prefix(database_prefix)
        .is_some_and(|suffix| !suffix.is_empty() && suffix.chars().all(|ch| ch.is_ascii_digit()))
}

fn keep_test_database() -> bool {
    std::env::var("IT_KEEP_DB").is_ok_and(|value| value == "1")
}

fn escape_sql_literal(value: &str) -> String {
    value.replace('\'', "''")
}

/// 注册进程退出清理；非 Unix 平台、共享库模式或 `IT_KEEP_DB=1` 时不注册。
fn register_exit_cleanup(superuser_url: &str, database: &str) {
    if keep_test_database() {
        return;
    }

    #[cfg(unix)]
    {
        if EXIT_CLEANUP
            .set(ExitCleanupSpec {
                superuser_url: superuser_url.to_string(),
                database: database.to_string(),
            })
            .is_err()
        {
            return;
        }

        // SAFETY: 回调只读取进程级 `OnceLock`，内部用 `catch_unwind` 拦截 panic；
        // `atexit` 在正常 test runner 退出时执行。
        unsafe {
            libc::atexit(run_exit_cleanup);
        }
    }
}

#[cfg(unix)]
extern "C" fn run_exit_cleanup() {
    let Some(spec) = EXIT_CLEANUP.get() else {
        return;
    };

    let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .map_err(|e| format!("创建退出清理 runtime 失败: {e}"))?;
        runtime.block_on(async {
            let maintenance_url = with_database(&spec.superuser_url, "postgres");
            let maintenance = connect(&maintenance_url).await.map_err(|e| e.to_string())?;
            let result = drop_database(&maintenance, &spec.database).await;
            let _ = maintenance.close().await;
            result
        })
    }));

    match outcome {
        Ok(Ok(())) => eprintln!("[it] dropped test database {}", spec.database),
        Ok(Err(err)) => eprintln!(
            "[it] failed to drop test database {} on exit: {err}",
            spec.database
        ),
        Err(_) => eprintln!(
            "[it] panicked while dropping test database {} on exit",
            spec.database
        ),
    }
}

/// 建模板（按需）→ 克隆出 target → 连上 target
async fn build_and_clone(
    guard: &DatabaseConnection,
    root_url: &str,
    template: &str,
    target: &str,
    rebuild_template: bool,
) -> Result<DatabaseConnection, String> {
    ensure_template(guard, root_url, template, rebuild_template).await?;

    if db_exists(guard, target).await? {
        drop_database(guard, target).await?;
    }
    exec(
        guard,
        &format!("CREATE DATABASE \"{target}\" TEMPLATE \"{template}\""),
    )
    .await
    .map_err(|e| format!("从模板克隆测试库 {target} 失败: {e}"))?;

    let root = connect(&with_database(root_url, target))
        .await
        .map_err(|e| format!("连接测试库 {target} 失败: {e}"))?;

    exec(guard, &advisory_lock(&db_lock_key(target))).await?;

    Ok(root)
}

/// 确保模板库存在且与当前迁移/roles.sql 一致
async fn ensure_template(
    guard: &DatabaseConnection,
    root_url: &str,
    template: &str,
    rebuild_template: bool,
) -> Result<(), String> {
    let exists = db_exists(guard, template).await?;

    if exists && rebuild_template {
        drop_database(guard, template).await?;
    }
    if !exists || rebuild_template {
        exec(guard, &format!("CREATE DATABASE \"{template}\"")).await?;
    }

    let template_conn = connect(&with_database(root_url, template))
        .await
        .map_err(|e| format!("连接模板库 {template} 失败: {e}"))?;

    // 迁移数对不上就补跑（例如刚加了新迁移），避免模板库悄悄落后于代码
    let applied = applied_migrations(&template_conn).await?;
    let expected = Migrator::migrations().len() as i64;
    if applied != expected {
        // 逐条提交：枚举加值与「引用该值」的 DDL 必须分属不同事务（见 `migration::up_all`）
        migration::up_all(&template_conn)
            .await
            .map_err(|e| format!("模板库执行迁移失败: {e}"))?;
    }

    // 脚本指纹单独比一次：改 roles.sql 既不动迁移数，也不保证让策略数变成 0。
    // 策略数为 0 仍然保留：roles.sql 中途报错时迁移已提交，模板停在缺授权的半成品状态。
    let fingerprint = roles_sql_fingerprint()?;
    let roles_drifted = roles_sql_drifted(&template_conn, &fingerprint).await?;
    if applied != expected || roles_drifted || policy_count(&template_conn).await? == 0 {
        check_roles_sql_preconditions(&template_conn).await?;
        apply_roles_sql(&template_conn, template).await?;
        mark_roles_sql(&template_conn, template, &fingerprint).await?;
        eprintln!("[it] template database {template}: ready (migrations {expected} + roles.sql)");
    }

    let _ = template_conn.close().await;
    Ok(())
}

/// public schema 下的策略数量（0 说明 roles.sql 没跑到授权那一步）
async fn policy_count(conn: &DatabaseConnection) -> Result<i64, String> {
    let row = conn
        .query_one(Statement::from_string(
            DbBackend::Postgres,
            "SELECT count(*) AS v FROM pg_policies WHERE schemaname = 'public'".to_string(),
        ))
        .await
        .map_err(|e| format!("统计 pg_policies 失败: {e}"))?
        .ok_or_else(|| "统计 pg_policies 无返回行".to_string())?;
    row.try_get::<i64>("", "v")
        .map_err(|e| format!("读取策略数量失败: {e}"))
}

/// 校验 `migration/src/roles.sql` 的前置条件，不满足时给出可直接照做的修复建议
///
/// 脚本开头会检查「角色 root 存在且是超级用户」（生产由 compose.yaml 的
/// `POSTGRES_USER=root` 保证）。这条不满足时整份脚本会直接中止，
/// 与其让用例看到一堆 permission denied / RLS 空结果，不如在这里说清楚。
pub(crate) async fn check_roles_sql_preconditions(conn: &DatabaseConnection) -> Result<(), String> {
    const SQL: &str = "SELECT current_user::text AS current_role, \
                       (SELECT rolsuper FROM pg_roles WHERE rolname = current_user) AS self_super, \
                       (SELECT rolsuper FROM pg_roles WHERE rolname = 'root') AS root_super";

    let row = conn
        .query_one(Statement::from_string(DbBackend::Postgres, SQL.to_string()))
        .await
        .map_err(|e| format!("检查 roles.sql 前置条件失败: {e}"))?
        .ok_or_else(|| "检查 roles.sql 前置条件无返回行".to_string())?;

    let current_role = |column: &str| -> Result<String, String> {
        row.try_get::<String>("", column)
            .map_err(|e| format!("读取 {column} 失败: {e}"))
    };

    let self_is_super = row
        .try_get::<bool>("", "self_super")
        .map_err(|e| format!("读取 self_super 失败: {e}"))?;
    if !self_is_super {
        return Err(format!(
            "roles.sql 需要以超级用户执行，当前连接角色是 {}；用 IT_SUPERUSER_URL 指定超级用户连接串",
            current_role("current_role")?
        ));
    }

    match row
        .try_get::<Option<bool>>("", "root_super")
        .map_err(|e| format!("读取 root_super 失败: {e}"))?
    {
        Some(true) => Ok(()),
        Some(false) => Err(
            "roles.sql 的前置条件不满足：角色 root 不是超级用户（依赖容器应由 POSTGRES_USER=root 初始化）。\
             用超级用户执行一次 `ALTER ROLE root SUPERUSER;` 即可对齐 compose.yaml 的既定模型"
                .to_string(),
        ),
        None => Err(
            "roles.sql 的前置条件不满足：角色 root 不存在（依赖容器应由 POSTGRES_USER=root 初始化）"
                .to_string(),
        ),
    }
}

/// 已应用的迁移数量；空库（还没有 `seaql_migrations`）按 0 计
async fn applied_migrations(conn: &DatabaseConnection) -> Result<i64, String> {
    // 表不存在时不能直接 SELECT：SQL 在解析期就会报「relation does not exist」，
    // CASE / to_regclass 都救不了，只能先单独问一次
    let migrated_table = conn
        .query_one(Statement::from_string(
            DbBackend::Postgres,
            "SELECT to_regclass('public.seaql_migrations')::text AS v".to_string(),
        ))
        .await
        .map_err(|e| format!("检查 seaql_migrations 失败: {e}"))?
        .ok_or_else(|| "检查 seaql_migrations 无返回行".to_string())?
        .try_get::<Option<String>>("", "v")
        .map_err(|e| format!("读取 to_regclass 结果失败: {e}"))?;

    if migrated_table.is_none() {
        return Ok(0);
    }

    let row = conn
        .query_one(Statement::from_string(
            DbBackend::Postgres,
            "SELECT count(*) AS v FROM seaql_migrations".to_string(),
        ))
        .await
        .map_err(|e| format!("查询 seaql_migrations 失败: {e}"))?
        .ok_or_else(|| "查询 seaql_migrations 无返回行".to_string())?;
    row.try_get::<i64>("", "v")
        .map_err(|e| format!("读取迁移数量失败: {e}"))
}

/// 应用 `migration/src/roles.sql`
///
/// 只做一处替换：脚本里的库名变量。PostgreSQL 的**数据库级** ACL 不随 `TEMPLATE` 克隆，
/// 其余授权、RLS 策略都在库内 catalog 里，会被克隆带走——所以替换成模板库自己的名字即可。
pub(crate) async fn apply_roles_sql(
    conn: &DatabaseConnection,
    database: &str,
) -> Result<(), String> {
    let path = roles_sql_path();
    let sql =
        std::fs::read_to_string(&path).map_err(|e| format!("读取 {} 失败: {e}", path.display()))?;
    let sql = sql.replace(
        "v_db_name TEXT := 'rust_web_template'",
        &format!("v_db_name TEXT := '{database}'"),
    );

    // 多条语句 + DO 块必须走简单查询协议（raw_sql），等价于 `psql -1`
    let pool = conn.get_postgres_connection_pool();
    sea_orm::sqlx::raw_sql(&sql)
        .execute(pool)
        .await
        .map_err(|e| format!("应用 roles.sql 到 {database} 失败: {e}"))?;
    Ok(())
}

/// `migration/src/roles.sql` 的路径
fn roles_sql_path() -> std::path::PathBuf {
    crate::harness::repo_root().join("migration/src/roles.sql")
}

/// 当前 `roles.sql` 的内容指纹
fn roles_sql_fingerprint() -> Result<String, String> {
    let path = roles_sql_path();
    let content = std::fs::read(&path).map_err(|e| format!("读取 {} 失败: {e}", path.display()))?;
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    content.hash(&mut hasher);
    Ok(format!("{:016x}", hasher.finish()))
}

/// 模板库登记的指纹是否已经落后于当前脚本
async fn roles_sql_drifted(conn: &DatabaseConnection, fingerprint: &str) -> Result<bool, String> {
    let row = conn
        .query_one(Statement::from_string(
            DbBackend::Postgres,
            "SELECT current_setting('it.roles_sql_fingerprint', true) AS v".to_string(),
        ))
        .await
        .map_err(|e| format!("读取 roles.sql 指纹失败: {e}"))?
        .ok_or_else(|| "读取 roles.sql 指纹无返回行".to_string())?;
    let marker = row
        .try_get::<Option<String>>("", "v")
        .map_err(|e| format!("读取 roles.sql 指纹失败: {e}"))?;
    Ok(marker.as_deref() != Some(fingerprint))
}

/// 把当前脚本指纹登记到模板库（库级 GUC，`CREATE DATABASE ... TEMPLATE` 会一并克隆）
async fn mark_roles_sql(
    conn: &DatabaseConnection,
    database: &str,
    fingerprint: &str,
) -> Result<(), String> {
    exec(
        conn,
        &format!("ALTER DATABASE \"{database}\" SET it.roles_sql_fingerprint = '{fingerprint}'"),
    )
    .await
    .map_err(|e| format!("登记 roles.sql 指纹失败: {e}"))
}

/// 取单列结果（SQL 里请把目标列写成 `AS v`）
pub async fn query_values<T>(conn: &DatabaseConnection, sql: &str) -> Vec<T>
where
    T: sea_orm::TryGetable,
{
    let rows = query_rows(conn, sql).await;
    rows.iter()
        .map(|row| {
            row.try_get::<T>("", "v")
                .unwrap_or_else(|e| panic!("读取列 v 失败: {e}\nSQL: {sql}"))
        })
        .collect()
}

/// 取单个整数（SQL 里请把目标列写成 `AS v`）
pub(crate) async fn query_i64(conn: &DatabaseConnection, sql: &str) -> i64 {
    let rows = query_rows(conn, sql).await;
    let row = rows
        .first()
        .unwrap_or_else(|| panic!("SQL 无返回行: {sql}"));

    // PostgreSQL 的 int4/int2 不会自动转成 i64（`SELECT 1`、`has_*_privilege` 等都常见）
    if let Ok(value) = row.try_get::<i64>("", "v") {
        return value;
    }
    if let Ok(value) = row.try_get::<i32>("", "v") {
        return value as i64;
    }
    if let Ok(value) = row.try_get::<i16>("", "v") {
        return value as i64;
    }
    panic!("读取列 v 失败（整数类型不兼容，必要时显式转换 ::bigint）\nSQL: {sql}")
}

/// 执行查询并返回原始结果行
pub(crate) async fn query_rows(conn: &DatabaseConnection, sql: &str) -> Vec<QueryResult> {
    match conn
        .query_all(Statement::from_string(DbBackend::Postgres, sql.to_string()))
        .await
    {
        Ok(rows) => rows,
        Err(e) => {
            // 失败信息里带上连接池状态：pool timeout 时一眼能看出是池空还是连不上
            let pool = conn.get_postgres_connection_pool();
            panic!(
                "SQL 执行失败: {e}\n连接池: size={} idle={} closed={}\nSQL: {sql}",
                pool.size(),
                pool.num_idle(),
                pool.is_closed()
            )
        },
    }
}

async fn db_exists(conn: &DatabaseConnection, name: &str) -> Result<bool, String> {
    let sql = format!("SELECT 1 AS v FROM pg_database WHERE datname = '{name}'");
    conn.query_one(Statement::from_string(DbBackend::Postgres, sql))
        .await
        .map(|row| row.is_some())
        .map_err(|e| format!("查询 pg_database 失败: {e}"))
}

async fn drop_database(conn: &DatabaseConnection, name: &str) -> Result<(), String> {
    // WITH (FORCE) 会断开残留会话（PG13+，依赖容器是 PG17）
    exec(
        conn,
        &format!("DROP DATABASE IF EXISTS \"{name}\" WITH (FORCE)"),
    )
    .await
}

/// 执行 SQL（内部用于建/删库与咨询锁，也供用例准备数据）
pub(crate) async fn exec(conn: &DatabaseConnection, sql: &str) -> Result<(), String> {
    conn.execute_unprepared(sql)
        .await
        .map(|_| ())
        .map_err(|e| format!("执行 SQL 失败: {e}\nSQL: {sql}"))
}

/// 一个临时库：`CREATE DATABASE` 造出来，用例用完连库一起删掉
///
/// 需要「库里还没有代码里的新东西」这种状态时不能复用模板克隆出来的测试库——那份库
/// 已经是全量迁移之后的样子。用例：老库追赶迁移（`it/tests/schema_contract.rs`）。
pub struct ScratchDatabase {
    /// 库名
    pub name: String,
    /// 指向该库的 root 连接：用例在它上面跑迁移、查结果
    pub conn: DatabaseConnection,
    /// 建库 / 删库用的维护连接（连在 `postgres` 上）
    maintenance: DatabaseConnection,
}

impl ScratchDatabase {
    /// 删库（`WITH (FORCE)` 断开残留会话）并关掉两条连接
    pub async fn remove(self) {
        let _ = self.conn.close().await;
        let sql = format!("DROP DATABASE IF EXISTS \"{}\" WITH (FORCE)", self.name);
        if let Err(err) = exec(&self.maintenance, &sql).await {
            eprintln!(
                "[it] failed to drop temporary database {} (may be cleaned up manually): {err}",
                self.name
            );
        }
        let _ = self.maintenance.close().await;
    }
}

/// 造一个空库并连上（同名库已存在就先删掉）
///
/// 连接串用超级用户那份（[`crate::harness::Harness::superuser_url`]）：`CREATE DATABASE`
/// 需要 CREATEDB 权限，普通业务角色没有。
pub async fn scratch_database(superuser_url: &str, name: &str) -> Result<ScratchDatabase, String> {
    let maintenance_url = with_database(superuser_url, "postgres");
    let maintenance = connect(&maintenance_url)
        .await
        .map_err(|e| format!("连接 {maintenance_url} 失败: {e}"))?;

    drop_database(&maintenance, name).await?;
    exec(&maintenance, &format!("CREATE DATABASE \"{name}\"")).await?;

    let conn = connect(&with_database(superuser_url, name))
        .await
        .map_err(|e| format!("连接临时库 {name} 失败: {e}"))?;

    Ok(ScratchDatabase {
        name: name.to_string(),
        conn,
        maintenance,
    })
}

fn advisory_lock(key: &str) -> String {
    format!("SELECT pg_advisory_lock(hashtextextended('{key}', 0)) AS v")
}

fn advisory_unlock(key: &str) -> String {
    format!("SELECT pg_advisory_unlock(hashtextextended('{key}', 0)) AS v")
}

fn db_lock_key(database: &str) -> String {
    format!("rt_it:db:{database}")
}
