use std::fmt;

use nu_ansi_term::Style;
use tracing::field::{Field, Visit};
use tracing_log::LogTracer;
use tracing_subscriber::{
    EnvFilter, Layer as _, Registry,
    field::RecordFields,
    filter::filter_fn,
    fmt::{FormatFields, format::Writer},
    layer::SubscriberExt,
};

use crate::sql_logging_init::SQLX_QUERY_TARGET;
use crate::{InitResult, project_error, project_info};

/// SQL 字段格式化：把语句日志渲染成 `elapsed=…, sql=…`，其中 SQL 已注入真实参数值。
///
/// 时间戳、级别、span、target 和颜色都交回 tracing 默认格式化器，
/// 这里只负责字段渲染。
#[derive(Default)]
struct SqlFieldsFormat;

impl<'a> FormatFields<'a> for SqlFieldsFormat {
    fn format_fields<R: RecordFields>(&self, mut writer: Writer<'a>, fields: R) -> fmt::Result {
        let mut collected = CollectedFields::default();
        fields.record(&mut collected);

        let sql = collected
            .raw("db.statement")
            .filter(|statement| !statement.is_empty())
            .or_else(|| collected.raw("summary"));
        if let (Some(sql), Some(elapsed)) = (sql, collected.field("elapsed")) {
            let sql = sql.split_whitespace().collect::<Vec<_>>().join(" ");
            let mut parts = vec![format!("elapsed={}", elapsed.value)];
            if let Some(rows_affected) = collected.field("rows_affected") {
                parts.push(format!("rows_affected={}", rows_affected.value));
            }
            if let Some(rows_returned) = collected.field("rows_returned") {
                parts.push(format!("rows_returned={}", rows_returned.value));
            }
            let failed = is_true_field(collected.field("failed"));
            if failed {
                parts.push("failed=true".to_string());
            }
            parts.push(format!("sql={sql}"));

            // `slow_threshold` 来自 SQLx 的语句日志，`slow` 来自本项目的 metric 回调
            let slow = is_true_field(collected.field("slow"))
                || collected.field("slow_threshold").is_some();
            if slow {
                write!(writer, "slow SQL: ")?;
            } else if failed {
                write!(writer, "failed SQL: ")?;
            }
            return write!(writer, "{}", parts.join(", "));
        }

        write_default_fields(&mut writer, &collected.fields)
    }
}

/// 收集 event / span 字段，保留原始字符串供 SQL 渲染使用。
#[derive(Default)]
struct CollectedFields {
    fields: Vec<CollectedField>,
}

struct CollectedField {
    name: String,
    value: String,
    raw: Option<String>,
}

impl CollectedFields {
    fn raw(&self, name: &str) -> Option<&str> {
        self.field(name).and_then(|field| field.raw.as_deref())
    }

    fn field(&self, name: &str) -> Option<&CollectedField> {
        self.fields.iter().find(|field| field.name == name)
    }
}

impl Visit for CollectedFields {
    fn record_str(&mut self, field: &Field, value: &str) {
        self.fields.push(CollectedField {
            name: field.name().to_string(),
            value: format!("{value:?}"),
            raw: Some(value.to_string()),
        });
    }

    fn record_debug(&mut self, field: &Field, value: &dyn fmt::Debug) {
        self.fields.push(CollectedField {
            name: field.name().to_string(),
            value: format!("{value:?}"),
            raw: None,
        });
    }
}

/// 判断记录的布尔字段是否为 `true`（字段缺失或 `false` 都视为否）。
fn is_true_field(field: Option<&CollectedField>) -> bool {
    field.is_some_and(|field| field.value == "true")
}

/// 非 SQL 字段（主要是 span 字段）沿用 tracing 默认样式。
fn write_default_fields(writer: &mut Writer<'_>, fields: &[CollectedField]) -> fmt::Result {
    let ansi = writer.has_ansi_escapes();
    let italic = if ansi {
        Style::new().italic()
    } else {
        Style::new()
    };
    let dimmed = if ansi {
        Style::new().dimmed()
    } else {
        Style::new()
    };

    for (index, field) in fields.iter().enumerate() {
        if index > 0 {
            writer.write_char(' ')?;
        }
        if field.name == "message" {
            write!(writer, "{}", field.raw.as_deref().unwrap_or(&field.value))?;
        } else {
            write!(
                writer,
                "{}{}{}",
                italic.paint(&field.name),
                dimmed.paint("="),
                field.value
            )?;
        }
    }
    Ok(())
}

pub async fn initialize_log_tracing() -> InitResult {
    if let Err(e) = LogTracer::init() {
        project_error!("Failed to set logger: {}", e);
        return Err(format!("failed to set logger: {e}").into());
    }

    let env_filter = if cfg!(debug_assertions) {
        EnvFilter::new("debug")
    } else {
        EnvFilter::new("info")
    };

    let sql_fmt_layer = tracing_subscriber::fmt::layer()
        .with_ansi(true)
        .fmt_fields(SqlFieldsFormat)
        .with_filter(filter_fn(|metadata| {
            metadata.is_span() || metadata.target() == SQLX_QUERY_TARGET
        }));

    let fmt_layer = tracing_subscriber::fmt::layer()
        .with_ansi(true)
        .with_filter(filter_fn(|metadata| metadata.target() != SQLX_QUERY_TARGET));

    let subscriber = Registry::default()
        .with(env_filter)
        .with(tracing_error::ErrorLayer::default())
        .with(sql_fmt_layer)
        .with(fmt_layer)
        .with(tracing_error::ErrorLayer::default());

    if let Err(e) = tracing::subscriber::set_global_default(subscriber) {
        project_error!("Failed to set subscriber: {}", e);
        return Err(format!("failed to set log subscriber: {e}").into());
    }

    if cfg!(debug_assertions) {
        project_info!("Log tracing initialized successfully in debug mode");
    } else {
        project_info!("Log tracing initialized successfully in release mode");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::{
        io::Write,
        sync::{Arc, Mutex},
    };

    use tracing_subscriber::fmt::MakeWriter;

    use super::*;

    #[derive(Clone)]
    struct BufferWriter(Arc<Mutex<Vec<u8>>>);

    impl Write for BufferWriter {
        fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
            self.0.lock().unwrap().extend_from_slice(buf);
            Ok(buf.len())
        }

        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }

    impl<'a> MakeWriter<'a> for BufferWriter {
        type Writer = Self;

        fn make_writer(&'a self) -> Self::Writer {
            self.clone()
        }
    }

    #[test]
    fn sql_is_rendered_at_info_with_full_statement() {
        let buffer = BufferWriter(Arc::new(Mutex::new(Vec::new())));
        let subscriber = Registry::default()
            .with(
                tracing_subscriber::fmt::layer()
                    .with_ansi(false)
                    .fmt_fields(SqlFieldsFormat)
                    .with_writer(buffer.clone())
                    .with_filter(filter_fn(|metadata| {
                        metadata.is_span() || metadata.target() == SQLX_QUERY_TARGET
                    })),
            )
            .with(
                tracing_subscriber::fmt::layer()
                    .with_ansi(false)
                    .with_writer(buffer.clone())
                    .with_filter(filter_fn(|metadata| metadata.target() != SQLX_QUERY_TARGET)),
            );

        tracing::subscriber::with_default(subscriber, || {
            let span = tracing::info_span!("list_objects", prefix = "uploads/");
            let _guard = span.enter();
            tracing::info!(target: "server_test", "Normal business log");
            let elapsed = std::time::Duration::from_millis(12);
            tracing::info!(
                target: SQLX_QUERY_TARGET,
                summary = "SELECT \"tb_user\".\"id\", \"tb_user\".\"username\"",
                db.statement =
                    "\n\nSELECT \"tb_user\".\"id\", \"tb_user\".\"username\" FROM \"tb_user\" \
                     WHERE \"tb_user\".\"id\" = $1\n",
                rows_affected = 0_u64,
                rows_returned = 3_u64,
                elapsed = ?elapsed,
            );
        });

        let output = String::from_utf8(buffer.0.lock().unwrap().clone()).unwrap();
        assert!(output.contains(" INFO "), "unexpected output: {output}");
        assert!(
            output.contains("list_objects{prefix=\"uploads/\"}: sqlx::query:"),
            "unexpected output: {output}"
        );
        assert!(
            output.contains(
                "elapsed=12ms, rows_affected=0, rows_returned=3, \
                 sql=SELECT \"tb_user\".\"id\", \"tb_user\".\"username\" FROM \"tb_user\" \
                 WHERE \"tb_user\".\"id\" = $1"
            ),
            "unexpected output: {output}"
        );
        assert!(!output.contains("summary="), "unexpected output: {output}");
        assert_eq!(
            output.matches("Normal business log").count(),
            1,
            "unexpected output: {output}"
        );
        assert_eq!(
            output.matches("sql=SELECT").count(),
            1,
            "unexpected output: {output}"
        );
    }

    #[test]
    fn sql_keeps_ansi_colors() {
        let buffer = BufferWriter(Arc::new(Mutex::new(Vec::new())));
        let subscriber = Registry::default().with(
            tracing_subscriber::fmt::layer()
                .with_ansi(true)
                .fmt_fields(SqlFieldsFormat)
                .with_writer(buffer.clone()),
        );

        tracing::subscriber::with_default(subscriber, || {
            tracing::info!(
                target: SQLX_QUERY_TARGET,
                summary = "SELECT 1",
                db.statement = "",
                rows_affected = 0_u64,
                rows_returned = 1_u64,
                elapsed = ?std::time::Duration::from_micros(150),
            );
        });

        let output = String::from_utf8(buffer.0.lock().unwrap().clone()).unwrap();
        assert!(
            output.contains("\u{1b}[32m INFO\u{1b}[0m"),
            "unexpected output: {output:?}"
        );
        assert!(
            output.contains("\u{1b}[2m"),
            "unexpected output: {output:?}"
        );
    }

    #[test]
    fn slow_sql_is_rendered_at_warn() {
        let buffer = BufferWriter(Arc::new(Mutex::new(Vec::new())));
        let subscriber = Registry::default().with(
            tracing_subscriber::fmt::layer()
                .with_ansi(false)
                .fmt_fields(SqlFieldsFormat)
                .with_writer(buffer.clone()),
        );

        tracing::subscriber::with_default(subscriber, || {
            let span = tracing::info_span!("list_objects");
            let _guard = span.enter();
            let elapsed = std::time::Duration::from_millis(1234);
            tracing::warn!(
                target: SQLX_QUERY_TARGET,
                summary = "SELECT \"tb_user\".\"id\", \"tb_user\".\"username\"",
                db.statement =
                    "\n\nSELECT \"tb_user\".\"id\", \"tb_user\".\"username\" FROM \"tb_user\"\n",
                rows_affected = 0_u64,
                rows_returned = 3_u64,
                elapsed = ?elapsed,
                slow_threshold = ?std::time::Duration::from_secs(1),
                "slow statement: execution time exceeded alert threshold"
            );
        });

        let output = String::from_utf8(buffer.0.lock().unwrap().clone()).unwrap();
        assert!(output.contains(" WARN "), "unexpected output: {output}");
        assert!(
            output.contains(
                "slow SQL: elapsed=1.234s, rows_affected=0, \
                 rows_returned=3, sql=SELECT \"tb_user\".\"id\", \"tb_user\".\"username\" \
                 FROM \"tb_user\""
            ),
            "unexpected output: {output}"
        );
        assert!(!output.contains("summary="), "unexpected output: {output}");
    }

    #[test]
    fn failed_sql_is_rendered_at_warn() {
        let buffer = BufferWriter(Arc::new(Mutex::new(Vec::new())));
        let subscriber = Registry::default().with(
            tracing_subscriber::fmt::layer()
                .with_ansi(false)
                .fmt_fields(SqlFieldsFormat)
                .with_writer(buffer.clone()),
        );

        tracing::subscriber::with_default(subscriber, || {
            let elapsed = std::time::Duration::from_millis(3);
            tracing::warn!(
                target: SQLX_QUERY_TARGET,
                elapsed = ?elapsed,
                db.statement = "UPDATE tb_user SET status = 'banned' WHERE id = 42",
                failed = true,
            );
            tracing::info!(
                target: SQLX_QUERY_TARGET,
                elapsed = ?elapsed,
                db.statement = "SELECT 1",
                failed = false,
            );
        });

        let output = String::from_utf8(buffer.0.lock().unwrap().clone()).unwrap();
        assert!(output.contains(" WARN "), "unexpected output: {output}");
        assert!(
            output.contains(
                "failed SQL: elapsed=3ms, failed=true, \
                 sql=UPDATE tb_user SET status = 'banned' WHERE id = 42"
            ),
            "unexpected output: {output}"
        );
        assert!(
            output.contains("sql=SELECT 1"),
            "unexpected output: {output}"
        );
        assert!(
            !output.contains("failed=false"),
            "unexpected output: {output}"
        );
    }

    #[test]
    fn metric_callback_event_renders_values_in_sql() {
        let buffer = BufferWriter(Arc::new(Mutex::new(Vec::new())));
        let subscriber = Registry::default().with(
            tracing_subscriber::fmt::layer()
                .with_ansi(false)
                .fmt_fields(SqlFieldsFormat)
                .with_writer(buffer.clone()),
        );

        // `sql_logging_init::log_statement!` 实际写出的字段组合（SQL 已注入参数值）
        tracing::subscriber::with_default(subscriber, || {
            let elapsed = std::time::Duration::from_micros(942);
            tracing::info!(
                target: SQLX_QUERY_TARGET,
                elapsed = ?elapsed,
                db.statement = "INSERT INTO \"tb_scheduled_task_record\" \
                                (\"task_name\", \"duration_ms\") \
                                VALUES ('cleanup-expired-files', 942)",
                slow = false,
                failed = false,
            );
        });

        let output = String::from_utf8(buffer.0.lock().unwrap().clone()).unwrap();
        assert!(
            output.contains(
                "elapsed=942µs, sql=INSERT INTO \"tb_scheduled_task_record\" \
                 (\"task_name\", \"duration_ms\") VALUES ('cleanup-expired-files', 942)"
            ),
            "unexpected output: {output}"
        );
        assert!(!output.contains("slow SQL"), "unexpected output: {output}");
        assert!(!output.contains("failed"), "unexpected output: {output}");
    }

    /// 端到端验证：SQL 日志必须带上注入真实值后的语句
    ///
    /// 依赖本机 dev 数据库（`make deps-up`），用于确认 SeaORM 的 metric 回调确实被触发。
    #[ignore = "requires running PostgreSQL"]
    #[tokio::test]
    async fn statement_log_injects_values_end_to_end() {
        use sea_orm::{ConnectOptions, ConnectionTrait, DbBackend, Statement, Value};

        let buffer = BufferWriter(Arc::new(Mutex::new(Vec::new())));
        let subscriber = Registry::default().with(EnvFilter::new("debug")).with(
            tracing_subscriber::fmt::layer()
                .with_ansi(false)
                .fmt_fields(SqlFieldsFormat)
                .with_writer(buffer.clone()),
        );
        let _guard = tracing::subscriber::set_default(subscriber);

        let mut options = ConnectOptions::new(
            "postgres://root:root@example.com@localhost:5432/rust_web_template",
        );
        options.sqlx_logging(false);
        let mut db = sea_orm::Database::connect(options).await.unwrap();
        crate::sql_logging_init::attach_statement_logging(&mut db);

        let statement = Statement::from_sql_and_values(
            DbBackend::Postgres,
            "SELECT $1::text AS name, $2::int AS n, $3::text AS missing",
            vec![
                Value::from("o'brien"),
                Value::from(7_i32),
                Value::from(None::<String>),
            ],
        );
        db.query_one(statement).await.unwrap();

        let output = String::from_utf8(buffer.0.lock().unwrap().clone()).unwrap();
        assert_eq!(
            output.matches("sqlx::query").count(),
            1,
            "unexpected output: {output}"
        );
        assert!(
            output.contains(
                r"sql=SELECT E'o\'brien'::text AS name, 7::int AS n, NULL::text AS missing"
            ),
            "unexpected output: {output}"
        );
        assert!(!output.contains("$1"), "unexpected output: {output}");
    }
}
