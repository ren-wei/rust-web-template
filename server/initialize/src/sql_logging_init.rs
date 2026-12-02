use std::time::Duration;

use sea_orm::{DatabaseConnection, Statement};

/// 语句日志使用的日志 target，与 SQLx 内建的语句日志保持一致，
/// 便于 `log_tracing_init::SqlFieldsFormat` 统一渲染。
pub const SQLX_QUERY_TARGET: &str = "sqlx::query";

/// 慢 SQL 告警阈值：超过该耗时的语句以 WARN 输出。
pub const SLOW_SQL_THRESHOLD: Duration = Duration::from_secs(1);

/// 输出单条语句日志
///
/// `tracing` 的事件与 `enabled!` 都要求静态 level（每个调用点会生成 `static` 元数据），
/// 因此这里用宏按级别展开，而不是传入运行时的 `Level` 变量。
macro_rules! log_statement {
    ($level:ident, $info:expr, $slow:expr) => {{
        let info = $info;
        if tracing::enabled!(target: SQLX_QUERY_TARGET, tracing::Level::$level) {
            // 级别被过滤时不做参数注入，避免为不输出的日志拼接完整 SQL。
            let sql = render_statement(info.statement);
            tracing::event!(
                target: SQLX_QUERY_TARGET,
                tracing::Level::$level,
                db.statement = sql.as_str(),
                elapsed = ?info.elapsed,
                slow = $slow,
                failed = info.failed,
            );
        }
    }};
}

/// 为数据库连接挂载语句日志回调
///
/// SQLx 的语句日志只能输出 `$1` 这类占位符（参数值在二进制协议里已编码，日志侧拿不到），
/// 这里改用 SeaORM 的 metric 回调：它在语句执行完成后触发，能拿到带类型的参数值，
/// 因此可以输出注入真实值后的 SQL，日志里的语句可直接贴进 psql 复现。
///
/// 必须配合 `ConnectOptions::sqlx_logging(false)` 使用，否则同一条语句会输出两行日志。
/// 回调挂在连接池上，事务与流式查询会继承；`execute_unprepared` 不经过该回调。
pub fn attach_statement_logging(db: &mut DatabaseConnection) {
    db.set_metric_callback(|info| {
        let slow = info.elapsed >= SLOW_SQL_THRESHOLD;
        if info.failed || slow {
            log_statement!(WARN, info, slow);
        } else {
            log_statement!(INFO, info, false);
        }
    });
}

/// 渲染带真实参数值的 SQL
///
/// 参数由 SeaORM 按方言注入（字符串加引号并转义）。手写 SQL 可能出现占位符数量多于参数值，
/// 此时 SeaORM 按下标取值会越界 panic，因此退回原始占位符 SQL，保证日志路径不影响业务
/// （宁可少渲染参数值，也不能让日志把请求打挂）。
fn render_statement(statement: &Statement) -> String {
    let value_count = statement
        .values
        .as_ref()
        .map(|values| values.0.len())
        .unwrap_or_default();
    if value_count == 0 || !placeholders_fit(statement, value_count) {
        return statement.sql.clone();
    }

    statement.to_string()
}

/// 参数值是否足够覆盖 SQL 中的占位符
fn placeholders_fit(statement: &Statement, value_count: usize) -> bool {
    let builder = statement.db_backend.get_query_builder();
    let (placeholder, numbered) = builder.placeholder();
    if numbered {
        max_placeholder_index(&statement.sql, placeholder) <= value_count
    } else {
        // 非编号占位符（MySQL/SQLite 的 `?`）按出现次数估算，多算只会退回原始 SQL
        statement.sql.matches(placeholder).count() <= value_count
    }
}

/// 返回 SQL 中最大的编号占位符下标（`$3` -> 3），没有编号占位符时返回 0
fn max_placeholder_index(sql: &str, placeholder: &str) -> usize {
    let mut max_index = 0;
    let mut rest = sql;
    while let Some(offset) = rest.find(placeholder) {
        let digits = &rest[offset + placeholder.len()..];
        let len = digits
            .find(|digit: char| !digit.is_ascii_digit())
            .unwrap_or(digits.len());
        if let Ok(index) = digits[..len].parse::<usize>() {
            max_index = max_index.max(index);
        }
        rest = &rest[offset + placeholder.len()..];
    }
    max_index
}

#[cfg(test)]
mod tests {
    use sea_orm::{DbBackend, Value};

    use super::*;

    fn statement(sql: &str, values: Vec<Value>) -> Statement {
        Statement::from_sql_and_values(DbBackend::Postgres, sql, values)
    }

    #[test]
    fn renders_sql_with_injected_values() {
        let statement = statement(
            "INSERT INTO \"tb_scheduled_task_record\" (\"task_name\", \"duration_ms\", \"status\", \"error_message\") VALUES ($1, $2, $3, $4)",
            vec![
                Value::from("cleanup-expired-files"),
                Value::from(942_i64),
                Value::from("success"),
                Value::from(None::<String>),
            ],
        );

        assert_eq!(
            render_statement(&statement),
            "INSERT INTO \"tb_scheduled_task_record\" (\"task_name\", \"duration_ms\", \"status\", \"error_message\") VALUES ('cleanup-expired-files', 942, 'success', NULL)"
        );
    }

    #[test]
    fn escapes_quotes_in_values() {
        let statement = statement(
            "SELECT id FROM tb_user WHERE name = $1",
            vec![Value::from("o'brien")],
        );

        // SeaORM 负责按方言转义，日志里的值不会被误当成 SQL 结构
        assert_eq!(
            render_statement(&statement),
            r"SELECT id FROM tb_user WHERE name = E'o\'brien'"
        );
    }

    #[test]
    fn keeps_placeholder_sql_when_values_are_missing() {
        let statement = statement(
            "SELECT id FROM tb_user WHERE id = $1 AND name = $2",
            vec![Value::from(7_i32)],
        );

        assert_eq!(
            render_statement(&statement),
            "SELECT id FROM tb_user WHERE id = $1 AND name = $2"
        );
    }

    #[test]
    fn renders_unparameterized_sql_as_is() {
        let mut statement = statement("SELECT 1", vec![]);
        statement.values = None;

        assert_eq!(render_statement(&statement), "SELECT 1");
        assert_eq!(
            max_placeholder_index("SELECT $$ body $$, $NOT_A_NUMBER", "$"),
            0
        );
    }
}
