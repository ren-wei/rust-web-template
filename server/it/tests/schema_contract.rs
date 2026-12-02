//! 契约测试：库的结构/授权必须与仓库文件一致
//!
//! 判据全部**从仓库文件本身解析**（`migration/src/roles.sql`、迁移列表、种子迁移），
//! 不另抄一份清单——抄一份只会让清单先漂移。
//!
//! 默认跑在从模板克隆出来的测试库上；`IT_MODE=shared` 时跑在配置指定的库上，
//! 于是同一个文件也能用来审计真实环境（例如查 dev 库有没有漏掉 `roles.sql` 的新授权）。

use migration::{Migrator, MigratorTrait};
use server_it::harness::{Harness, db, harness, repo_root};

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn migrations_are_up_to_date() {
    let Some(it) = harness().await else {
        return;
    };

    let applied = it
        .query_i64("SELECT count(*) AS v FROM seaql_migrations")
        .await;
    let expected = Migrator::migrations().len() as i64;

    assert_eq!(
        applied, expected,
        "库里的迁移数量与代码不一致：模板库落后了？用 `IT_REBUILD_TEMPLATE=1` 重建"
    );
}

/// 一个空库必须能被 `migration::up_all` 完整搭出来
///
/// 守的是「一条迁移一个事务」这条规矩：`ALTER TYPE ... ADD VALUE` 加出来的枚举值在同一事务里
/// 不能被引用，而生产发布走的正是 `up_all`（`scripts/deploy-release.sh` 里的 `<name>-migrate up`），
/// 集成测试的模板库也是它建的。这里额外用**一次性空库**跑一遍，确保没有任何迁移依赖
/// 「库里先有别的对象」——那种依赖在老库上跑得通、在全新环境上会炸。
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn up_all_builds_a_fresh_database() {
    let Some(it) = harness().await else {
        return;
    };

    let scratch = db::scratch_database(it.superuser_url(), &format!("{}_fresh", it.database()))
        .await
        .expect("造临时库失败");

    if let Err(err) = migration::up_all(&scratch.conn).await {
        panic!("空库执行迁移失败（多半是迁移之间有依赖，或枚举加值与用值挤进了同一事务）: {err}");
    }

    assert!(
        Migrator::get_pending_migrations(&scratch.conn)
            .await
            .expect("读待执行迁移失败")
            .is_empty(),
        "空库跑完 up_all 后仍有待执行迁移"
    );

    // 种子确实落库了：后台角色 / 策略 / 内置菜单都不能是空的
    for table in ["sys_role", "casbin_rule", "sys_menu"] {
        let rows = db::query_values::<i64>(
            &scratch.conn,
            &format!("SELECT count(*)::bigint AS v FROM {table}"),
        )
        .await;
        assert!(
            rows.first().copied().unwrap_or_default() > 0,
            "{table} 没有被迁移填充"
        );
    }

    scratch.remove().await;
}

/// `tb_user.source` 必须是数据库枚举，而不是可写入任意字符串的 varchar
///
/// 模板把枚举值定义在 `m20240815_082808_create_enum_status` 里（与实体
/// `server/model/src/entities/sea_orm_active_enums.rs` 一一对应）；加值请另起一条
/// `ALTER TYPE ... ADD VALUE` 迁移，并记得同步这份断言。
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn user_source_column_is_an_enum() {
    let Some(it) = harness().await else {
        return;
    };

    let labels: Vec<String> = it
        .query_values(
            "SELECT e.enumlabel::text AS v FROM pg_enum e \
             JOIN pg_type t ON t.oid = e.enumtypid \
             WHERE t.typname = 'user_source' \
             ORDER BY e.enumsortorder",
        )
        .await;
    assert_eq!(
        labels,
        vec!["self_registered".to_string(), "admin".to_string()],
        "user_source 的枚举值不完整"
    );

    let source_type: Vec<String> = it
        .query_values(
            "SELECT format_type(a.atttypid, a.atttypmod) AS v \
             FROM pg_attribute a \
             JOIN pg_class c ON c.oid = a.attrelid \
             JOIN pg_namespace n ON n.oid = c.relnamespace \
             WHERE n.nspname = 'public' \
               AND c.relname = 'tb_user' \
               AND a.attname = 'source' AND a.attnum > 0 AND NOT a.attisdropped",
        )
        .await;
    assert_eq!(
        source_type,
        vec!["user_source".to_string()],
        "source 列类型应为枚举"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn roles_sql_grants_are_effective() {
    let Some(it) = harness().await else {
        return;
    };

    let grants = parse_grants(&roles_sql());
    assert!(
        grants.len() > 10,
        "从 roles.sql 里只解析出 {} 条授权，解析逻辑可能已经失效",
        grants.len()
    );

    let values = grants
        .iter()
        .map(|grant| {
            format!(
                "('{}', '{}', '{}')",
                grant.table,
                grant.privileges.join(", "),
                grant.role
            )
        })
        .collect::<Vec<_>>()
        .join(", ");

    // 返回「roles.sql 声明了、但库里没生效」的授权；表不存在也算漏配
    let sql = format!(
        "SELECT t.tbl || ' ' || t.priv || ' -> ' || t.role AS v \
         FROM (VALUES {values}) AS t(tbl, priv, role) \
         WHERE to_regclass('public.' || t.tbl) IS NULL \
            OR EXISTS ( \
                 SELECT 1 FROM unnest(string_to_array(t.priv, ', ')) AS p(privilege) \
                 WHERE NOT has_table_privilege(t.role, 'public.' || t.tbl, p.privilege) \
               )"
    );
    let missing: Vec<String> = it.query_values(&sql).await;

    assert!(
        missing.is_empty(),
        "以下授权在 roles.sql 里声明了、库里却缺失（重跑 `make sync-roles` 或重建模板库）：{missing:#?}"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn roles_sql_rls_tables_are_protected() {
    let Some(it) = harness().await else {
        return;
    };

    let tables = parse_rls_tables(&roles_sql());
    assert!(
        tables.len() > 1,
        "从 roles.sql 里只解析出 {} 张 RLS 表，解析逻辑可能已经失效",
        tables.len()
    );

    let values = tables
        .iter()
        .map(|table| format!("('{table}')"))
        .collect::<Vec<_>>()
        .join(", ");

    // 返回「没开 RLS」或「开了 RLS 但没有任何策略」的表：
    // 后者会让受约束的角色查到空结果而不是报错，是最难排查的一类漂移
    let sql = format!(
        "SELECT t.tbl || \
            (CASE WHEN NOT EXISTS ( \
                 SELECT 1 FROM pg_class c JOIN pg_namespace n ON n.oid = c.relnamespace \
                 WHERE n.nspname = 'public' AND c.relname = t.tbl AND c.relrowsecurity \
             ) THEN ' 未启用 RLS' ELSE ' 没有任何策略' END) AS v \
         FROM (VALUES {values}) AS t(tbl) \
         WHERE NOT EXISTS ( \
                 SELECT 1 FROM pg_class c JOIN pg_namespace n ON n.oid = c.relnamespace \
                 WHERE n.nspname = 'public' AND c.relname = t.tbl AND c.relrowsecurity \
               ) \
            OR NOT EXISTS ( \
                 SELECT 1 FROM pg_policies p \
                 WHERE p.schemaname = 'public' AND p.tablename = t.tbl \
               )"
    );
    let unprotected: Vec<String> = it.query_values(&sql).await;

    assert!(
        unprotected.is_empty(),
        "以下表的行级安全与 roles.sql 不一致：{unprotected:#?}"
    );
}

/// 后台系统表与 Casbin 策略表对终端角色（customer / guest）完全不可见
///
/// 表名**从迁移文件名推导**（`migration/src/schemas/*_create_sys_*.rs`）：新增系统表自动进入断言，
/// 忘记在 roles.sql 里收紧授权会立刻被发现。
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn sys_tables_are_hidden_from_end_user_roles() {
    let Some(it) = harness().await else {
        return;
    };

    let mut tables = sys_table_names();
    assert!(
        tables.len() > 10,
        "只推导出 {} 张系统表，推导逻辑可能已经失效",
        tables.len()
    );
    tables.push("casbin_rule".to_string());

    let values = tables
        .iter()
        .map(|table| format!("('{table}')"))
        .collect::<Vec<_>>()
        .join(", ");

    let leaking: Vec<String> = it
        .query_values(&format!(
            "SELECT t.tbl || ' -> ' || r.role AS v \
             FROM (VALUES {values}) AS t(tbl) \
             CROSS JOIN (VALUES ('customer'), ('guest')) AS r(role) \
             WHERE has_table_privilege(r.role, 'public.' || t.tbl, 'SELECT')"
        ))
        .await;
    assert!(
        leaking.is_empty(),
        "终端角色不该能读这些表（roles.sql 只给 admin 授权）：{leaking:#?}"
    );
}

/// 系统配置 / 工作台 / 定时任务的后台策略（漏了就是 403）
///
/// 清单**从数据迁移源码里解析**（迁移里是写死的常量数组）：把策略抄进测试只会先漂移一步，
/// 解析出来再与迁移声明的长度对一次就够了。
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn admin_route_policies_are_seeded() {
    let Some(it) = harness().await else {
        return;
    };

    for file in [
        "m20260912_000003_sync_scheduled_task_route_policies.rs",
        "m20260912_000004_sync_dashboard_route_policies.rs",
        "m20260921_000003_sync_system_config_route_policies.rs",
        "m20261007_000001_sync_system_log_route_policies.rs",
    ] {
        let source = migration_source(file);
        let tuples = parse_tuples(&source);
        assert!(
            !tuples.is_empty(),
            "{file} 里没解析出策略，常量声明的写法可能变了"
        );

        let policies: Vec<(&str, &str, &str)> = tuples
            .iter()
            .map(|tuple| (tuple.0.as_str(), tuple.1.as_str(), tuple.2.as_str()))
            .collect();
        assert_policies_present(it, &policies).await;
    }
}

/// 读一份数据迁移源码
fn migration_source(file_name: &str) -> String {
    let path = repo_root().join("migration/src/datas").join(file_name);
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("读取 {} 失败: {e}", path.display()))
}

/// 从迁移文件名推导系统表名（`m20241023_091143_create_sys_menu.rs` -> `sys_menu`）
fn sys_table_names() -> Vec<String> {
    let dir = repo_root().join("migration/src/schemas");
    let mut names: Vec<String> = std::fs::read_dir(&dir)
        .unwrap_or_else(|e| panic!("读取 {} 失败: {e}", dir.display()))
        .filter_map(|entry| entry.ok())
        .map(|entry| entry.file_name().to_string_lossy().to_string())
        .filter_map(|file_name| {
            let (_, tail) = file_name.split_once("_create_")?;
            let (table, _) = tail.split_once(".rs")?;
            table.starts_with("sys_").then(|| table.to_string())
        })
        .collect();
    names.sort();
    names
}

/// 从源码里抠出 `("a", "b", "c")` 形式的三元组
///
/// 迁移里的清单是 `const X: [(&str, &str, &str); N] = [ ... ]`，元素有的写一行、有的摊三行，
/// 所以先抹掉所有空白再顺序扫；`format!("...")` 这类普通字符串常量会在「第二个字段不是字符串」
/// 时被丢掉，不会混进来。
fn parse_tuples(source: &str) -> Vec<(String, String, String)> {
    let flat: String = source.chars().filter(|ch| !ch.is_whitespace()).collect();
    let mut tuples = Vec::new();
    let mut rest = flat.as_str();

    while let Some(start) = rest.find("(\"") {
        let mut cursor = &rest[start + 1..];
        let mut fields = Vec::new();

        while fields.len() < 3 {
            let Some(after_open) = cursor.strip_prefix('"') else {
                break;
            };
            let Some(end) = after_open.find('"') else {
                break;
            };
            fields.push(after_open[..end].to_string());
            cursor = &after_open[end + 1..];

            if fields.len() < 3 {
                let Some(after_comma) = cursor.strip_prefix(',') else {
                    fields.clear();
                    break;
                };
                cursor = after_comma;
            }
        }

        if fields.len() == 3 {
            tuples.push((fields[0].clone(), fields[1].clone(), fields[2].clone()));
            rest = cursor.strip_prefix(',').unwrap_or(cursor);
        } else {
            rest = &rest[start + 2..];
        }
    }

    tuples
}

/// 断言这批 casbin 策略在库里有生效行
async fn assert_policies_present(it: &Harness, policies: &[(&str, &str, &str)]) {
    let policy_values = policies
        .iter()
        .map(|(role, path, method)| format!("('{role}', '{path}', '{method}')"))
        .collect::<Vec<_>>()
        .join(", ");
    let missing_policies: Vec<String> = it
        .query_values(&format!(
            "SELECT t.role || ' ' || t.method || ' ' || t.path AS v \
             FROM (VALUES {policy_values}) AS t(role, path, method) \
             WHERE NOT EXISTS ( \
                 SELECT 1 FROM casbin_rule c \
                 WHERE c.ptype = 'p' AND c.v0 = t.role AND c.v1 = 'built-in' \
                   AND c.v2 = t.path AND c.v3 = t.method \
             )"
        ))
        .await;
    assert!(
        missing_policies.is_empty(),
        "casbin 策略缺失（对应后台接口会被 403）：{missing_policies:#?}"
    );
}

fn roles_sql() -> String {
    let path = repo_root().join("migration/src/roles.sql");
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("读取 {} 失败: {e}", path.display()))
}

/// roles.sql 里声明的一条表级授权
struct Grant {
    table: String,
    privileges: Vec<String>,
    role: String,
}

/// 解析 `('table', 'SELECT, UPDATE', 'role')` 形式的授权元组
fn parse_grants(sql: &str) -> Vec<Grant> {
    sql.lines()
        .map(str::trim)
        .filter(|line| line.starts_with("('"))
        .filter_map(|line| {
            // 元组里不含转义单引号，按 `'` 切开后奇数位就是字段
            let fields: Vec<String> = line
                .split('\'')
                .enumerate()
                .filter(|(index, _)| index % 2 == 1)
                .map(|(_, field)| field.to_string())
                .collect();

            match fields.as_slice() {
                [table, privileges, role] => Some(Grant {
                    table: table.clone(),
                    privileges: privileges
                        .split(',')
                        .map(|privilege| privilege.trim().to_string())
                        .collect(),
                    role: role.clone(),
                }),
                _ => None,
            }
        })
        .collect()
}

/// 解析 `ALTER TABLE <name> ENABLE ROW LEVEL SECURITY` 里的表名
fn parse_rls_tables(sql: &str) -> Vec<String> {
    sql.lines()
        .map(str::trim)
        .filter(|line| line.contains("ENABLE ROW LEVEL SECURITY"))
        .filter_map(|line| {
            line.strip_prefix("ALTER TABLE ")?
                .split_whitespace()
                .next()
                .map(str::to_string)
        })
        .collect()
}
