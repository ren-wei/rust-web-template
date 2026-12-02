//! RLS 访问守卫测试
//!
//! 约定：使用 customer / guest 连接查询启用了行级安全（RLS）的表时，
//! 必须在事务内通过 `db_helper::exec_with_current_config` 设置会话变量。
//! 否则 RLS 策略条件求值为 NULL，查询结果被静默过滤为空（而不是报错），
//! 表现为功能"没数据"而不是"出错"，极难排查。
//!
//! 表清单直接从 `migration/src/roles.sql` 解析，避免两份清单漂移。
//!
//! 检查粒度是**函数**而不是文件：同一文件里往往既有配置好的访问、也有漏配的访问，
//! 按文件放行会让后者被前者掩护（`find_by_upload_link_and_upload_id` 就是这么漏过去的）。

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

/// roles.sql 中标记表启用 RLS 的关键字
const RLS_MARKER: &str = "ENABLE ROW LEVEL SECURITY";

/// 受 RLS 约束的连接必须使用的会话配置函数：
/// `exec_with_current_config` 是最常用的形态（自己开事务），
/// `set_current_config` 用于一个事务里要切换身份的场合（如临时传输建号后切到新前台用户）。
const SESSION_CONFIG_FNS: [&str; 2] = ["exec_with_current_config", "set_current_config"];

/// 需要设置会话变量的受限连接
const SCOPED_CONNECTIONS: [&str; 2] = ["get_customer_db_connection", "get_guest_db_connection"];

/// 读取 roles.sql，解析出启用 RLS 的表名
fn rls_tables() -> BTreeSet<String> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../migration/src/roles.sql");
    let sql =
        fs::read_to_string(&path).unwrap_or_else(|e| panic!("读取 {} 失败: {e}", path.display()));

    sql.lines()
        .filter(|line| line.contains(RLS_MARKER))
        .filter_map(|line| {
            let name = line
                .trim()
                .strip_prefix("ALTER TABLE ")?
                .split_whitespace()
                .next()?
                .trim();
            Some(name.to_string())
        })
        .collect()
}

/// 递归收集 src 下的所有 Rust 源文件
fn rust_sources(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(dir).unwrap_or_else(|e| panic!("读取 {} 失败: {e}", dir.display()))
    {
        let path = entry.expect("读取目录项失败").path();
        if path.is_dir() {
            rust_sources(&path, out);
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            out.push(path);
        }
    }
}

/// 函数签名行（含 `impl` 块里的缩进写法）
fn is_function_signature(line: &str) -> bool {
    ["async fn ", "fn ", "pub async fn ", "pub fn "]
        .iter()
        .any(|signature| line.starts_with(signature))
}

/// 按函数把源码切开，函数体不含签名之后的属性 / 注释；第一个块是模块级代码
fn split_functions(source: &str) -> Vec<(String, String)> {
    let mut blocks: Vec<(String, String)> = vec![(String::from("<模块级>"), String::new())];

    for line in source.lines() {
        let trimmed = line.trim_start();
        if is_function_signature(trimmed) {
            let name = trimmed
                .split_once('(')
                .and_then(|(head, _)| head.split_whitespace().last())
                .unwrap_or(trimmed)
                .to_string();
            blocks.push((name, String::new()));
        }
        let block = blocks.last_mut().expect("至少有一个块");
        block.1.push_str(line);
        block.1.push('\n');
    }

    blocks
}

/// 检查单个函数是否违反约定，返回违规说明
fn find_block_violation(
    function: &str,
    body: &str,
    rls_tables: &BTreeSet<String>,
) -> Option<String> {
    if !SCOPED_CONNECTIONS
        .iter()
        .any(|connection| body.contains(connection))
    {
        return None;
    }

    let touched: Vec<&str> = rls_tables
        .iter()
        .filter(|table| body.contains(&format!("{table}::")))
        .map(String::as_str)
        .collect();

    if touched.is_empty() || SESSION_CONFIG_FNS.iter().any(|f| body.contains(f)) {
        return None;
    }

    Some(format!(
        "{function}() 使用受限连接访问 RLS 表 [{}]，但未调用 {}",
        touched.join(", "),
        SESSION_CONFIG_FNS.join(" / ")
    ))
}

/// 检查单个文件是否违反约定，返回违规说明
fn find_violation(file: &str, source: &str, rls_tables: &BTreeSet<String>) -> Option<String> {
    let violation = split_functions(source)
        .into_iter()
        .find_map(|(function, body)| find_block_violation(&function, &body, rls_tables))?;

    Some(format!("{file}: {violation}"))
}

#[test]
fn scoped_connections_must_configure_rls_session() {
    let rls_tables = rls_tables();
    assert!(
        !rls_tables.is_empty(),
        "未从 roles.sql 解析到任何 RLS 表，守卫测试已失效"
    );

    let mut files = Vec::new();
    rust_sources(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("src"),
        &mut files,
    );
    assert!(files.len() > 50, "扫描到的源文件数量异常: {}", files.len());

    let mut violations = Vec::new();
    for path in &files {
        let name = path
            .strip_prefix(env!("CARGO_MANIFEST_DIR"))
            .unwrap_or(path)
            .display()
            .to_string();

        // db_helper 是会话配置的实现本身，不参与检查
        if name.ends_with("helper/db_helper.rs") {
            continue;
        }

        let source = fs::read_to_string(path).expect("读取源文件失败");
        if let Some(violation) = find_violation(&name, &source, &rls_tables) {
            violations.push(violation);
        }
    }

    assert!(
        violations.is_empty(),
        "发现 {} 处可能绕过 RLS 的访问：\n{}",
        violations.len(),
        violations.join("\n")
    );
}

#[test]
fn guard_detects_unconfigured_access() {
    let rls_tables = BTreeSet::from(["tb_order_item".to_string()]);

    let bad = "let db = db_helper::get_customer_db_connection().await?;\n\
               tb_order_item::Entity::find().one(db).await?;";
    assert!(
        find_violation("bad.rs", bad, &rls_tables).is_some(),
        "守卫应识别出未配置会话变量的访问"
    );

    let good = "let db = db_helper::get_customer_db_connection().await?;\n\
                db_helper::exec_with_current_config(db, config, async |txn| {\n\
                    tb_order_item::Entity::find().one(txn).await\n\
                }).await?;";
    assert!(
        find_violation("good.rs", good, &rls_tables).is_none(),
        "守卫不应误报已配置会话变量的访问"
    );

    let untouched = "let db = db_helper::get_customer_db_connection().await?;\n\
                     tb_coupon::Entity::find_by_id(1).one(db).await?;";
    assert!(
        find_violation("plain.rs", untouched, &rls_tables).is_none(),
        "守卫不应约束访问非 RLS 表的代码"
    );

    // 同一文件里既有配置好的、也有漏配的：按文件粒度的检查会漏掉后者
    let mixed = "async fn good() {\n\
                     let db = db_helper::get_customer_db_connection().await?;\n\
                     db_helper::exec_with_current_config(db, config, async |txn| {\n\
                         tb_order_item::Entity::find().one(txn).await\n\
                     }).await?;\n\
                 }\n\
                 async fn bad() {\n\
                     let db = db_helper::get_customer_db_connection().await?;\n\
                     tb_order_item::Entity::find().one(db).await?;\n\
                 }";
    let violation = find_violation("mixed.rs", mixed, &rls_tables)
        .expect("守卫应识别出被同文件其它函数掩护的漏配访问");
    assert!(
        violation.contains("bad()"),
        "违规说明应指出具体函数: {violation}"
    );
}
