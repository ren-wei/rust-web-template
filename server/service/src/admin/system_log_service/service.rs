//! 系统日志服务实现

use std::sync::Arc;

use async_trait::async_trait;
use server_config::SystemLogConfig;
use server_global::{global, project_error, project_warn};
use tracing::instrument;

use super::errors::SystemLogError;
use super::input::SystemLogQuery;
use super::output::{SystemLogEntry, SystemLogPage, level_of};
use super::ports::{JournalReaderPort, JournalRecord, JournalRequest};

/// 默认最低级别：WARNING
const DEFAULT_PRIORITY: u8 = 4;
/// 级别过滤在应用侧完成，先多取一些 journal 行再筛选
const FETCH_LINE_MULTIPLIER: u32 = 5;
/// 单次最多向 journalctl 读取的行数，避免一次拉取过多 JSON
const MAX_FETCH_LINES: u32 = 5000;
/// journalctl 优先级取值上限
const MAX_PRIORITY: u8 = 7;
/// 单元名长度上限
const MAX_UNIT_LEN: usize = 64;
/// 关键词长度上限
const MAX_KEYWORD_LEN: usize = 128;
/// 游标长度上限
const MAX_CURSOR_LEN: usize = 256;
/// 正文截断后的提示后缀
const TRUNCATED_SUFFIX: &str = "\n…（正文过长已截断）";
/// ANSI 转义起始字节
const ANSI_ESCAPE: u8 = 0x1b;

/// 系统日志服务 Trait
#[async_trait]
pub trait TSystemLogService: Send + Sync {
    /// 查询系统日志（只读）
    async fn list_system_logs(
        &self,
        query: SystemLogQuery,
    ) -> Result<SystemLogPage, SystemLogError>;
}

/// 依赖注入的系统日志服务
#[derive(Clone)]
pub struct SystemLogService {
    reader: Arc<dyn JournalReaderPort>,
}

impl SystemLogService {
    /// 创建新的系统日志服务实例
    pub fn new(reader: Box<dyn JournalReaderPort>) -> Self {
        Self {
            reader: Arc::from(reader),
        }
    }

    /// 读取系统日志配置；未配置或白名单为空都视为功能未开启
    async fn config(&self) -> Result<Arc<SystemLogConfig>, SystemLogError> {
        match global::get_config::<SystemLogConfig>().await {
            Some(config) if !config.units.is_empty() => Ok(config),
            Some(_) => {
                project_warn!("System log query rejected: system_log.units is empty");
                Err(SystemLogError::Disabled)
            },
            None => {
                project_warn!(
                    "System log query rejected: system_log is not configured in this environment"
                );
                Err(SystemLogError::Disabled)
            },
        }
    }
}

#[async_trait]
impl TSystemLogService for SystemLogService {
    #[instrument(skip_all)]
    async fn list_system_logs(
        &self,
        query: SystemLogQuery,
    ) -> Result<SystemLogPage, SystemLogError> {
        let config = self.config().await?;

        let unit = resolve_unit(&query, &config)?;
        let priority = resolve_priority(&query)?;
        let keyword = resolve_keyword(&query)?;
        let since = resolve_time("since", query.since.as_deref())?;
        let until = resolve_time("until", query.until.as_deref())?;
        let cursor = resolve_cursor(query.cursor.as_deref())?;
        let lines = query
            .lines
            .unwrap_or(config.default_lines)
            .clamp(1, config.max_lines.max(1));
        let fetch_lines = lines
            .saturating_mul(FETCH_LINE_MULTIPLIER)
            .min(MAX_FETCH_LINES)
            .max(lines);

        let request = JournalRequest {
            unit: unit.clone(),
            priority,
            keyword,
            since,
            until,
            fetch_lines,
            cursor,
            timeout_seconds: config.timeout_seconds,
        };

        let records = self.reader.read(request).await?;
        let (records, has_more) = select_records(records, priority, lines, fetch_lines);

        let entries: Vec<SystemLogEntry> = records
            .into_iter()
            .map(|record| {
                let (message, truncated) =
                    sanitize_message(&record.message, config.max_message_bytes);
                SystemLogEntry {
                    cursor: record.cursor,
                    timestamp: record.timestamp_millis,
                    priority: record.priority,
                    level: level_of(record.priority).to_string(),
                    unit: record.unit,
                    pid: record.pid,
                    message,
                    truncated,
                }
            })
            .collect();

        let cursor = entries.last().map(|entry| entry.cursor.clone());

        Ok(SystemLogPage {
            entries,
            cursor,
            has_more,
            available_units: config.units.clone(),
            unit,
        })
    }
}

/// 按应用侧恢复出的级别过滤，并只保留最近的 `lines` 条。
///
/// `fetch_lines` 是实际从 journal 读取的行数，可能大于 `lines`；
/// 只要读取触顶或匹配项超过展示上限，就提示前端可能还有更多。
fn select_records(
    records: Vec<JournalRecord>,
    priority: u8,
    lines: u32,
    fetch_lines: u32,
) -> (Vec<JournalRecord>, bool) {
    let fetched = records.len() as u32;
    let mut matched: Vec<JournalRecord> = records
        .into_iter()
        .filter(|record| record.priority <= priority)
        .collect();
    let has_more = fetched >= fetch_lines || matched.len() as u32 > lines;
    let start = matched.len().saturating_sub(lines as usize);
    let selected = matched.split_off(start);
    (selected, has_more)
}

/// 校验单元名：必须命中配置白名单，缺省取白名单第一个
fn resolve_unit(
    query: &SystemLogQuery,
    config: &SystemLogConfig,
) -> Result<String, SystemLogError> {
    let requested = query
        .unit
        .as_deref()
        .map(str::trim)
        .filter(|unit| !unit.is_empty());

    match requested {
        Some(unit) => {
            if unit.len() > MAX_UNIT_LEN || !config.units.iter().any(|allowed| allowed == unit) {
                project_error!(
                    "System log query rejected: unit is not in the allowlist, unit={}",
                    unit
                );
                return Err(SystemLogError::UnitNotAllowed);
            }
            Ok(unit.to_string())
        },
        None => Ok(config.units[0].clone()),
    }
}

/// 校验最低级别，缺省 WARNING
fn resolve_priority(query: &SystemLogQuery) -> Result<u8, SystemLogError> {
    match query.priority {
        None => Ok(DEFAULT_PRIORITY),
        Some(priority) if priority <= MAX_PRIORITY => Ok(priority),
        Some(priority) => {
            project_error!(
                "System log query rejected: priority out of range, priority={}",
                priority
            );
            Err(SystemLogError::InvalidArgument)
        },
    }
}

/// 校验关键词，空白视为未填写
fn resolve_keyword(query: &SystemLogQuery) -> Result<Option<String>, SystemLogError> {
    match query.keyword.as_deref().map(str::trim) {
        None | Some("") => Ok(None),
        Some(keyword) if keyword.chars().count() <= MAX_KEYWORD_LEN => {
            Ok(Some(keyword.to_string()))
        },
        Some(keyword) => {
            project_error!(
                "System log query rejected: keyword too long, len={}",
                keyword.chars().count()
            );
            Err(SystemLogError::InvalidArgument)
        },
    }
}

/// 校验时间参数
fn resolve_time(field: &str, value: Option<&str>) -> Result<Option<String>, SystemLogError> {
    match value.map(str::trim) {
        None | Some("") => Ok(None),
        Some(value) if is_valid_time(value) => Ok(Some(value.to_string())),
        Some(value) => {
            project_error!(
                "System log query rejected: invalid time format, field={} value={}",
                field,
                value
            );
            Err(SystemLogError::InvalidArgument)
        },
    }
}

/// 校验增量游标（journalctl 的游标是不透明串，只做字符集与长度约束）
fn resolve_cursor(value: Option<&str>) -> Result<Option<String>, SystemLogError> {
    match value.map(str::trim) {
        None | Some("") => Ok(None),
        Some(value)
            if value.len() <= MAX_CURSOR_LEN
                && value.chars().all(|c| {
                    c.is_ascii_alphanumeric() || matches!(c, '=' | ';' | ':' | '.' | '_' | '-')
                }) =>
        {
            Ok(Some(value.to_string()))
        },
        Some(_) => {
            project_error!("System log query rejected: invalid cursor format");
            Err(SystemLogError::InvalidArgument)
        },
    }
}

/// 时间参数白名单：相对时间（`-15m`）、绝对时间（`YYYY-MM-DD[ HH:MM[:SS]]`）与几个关键字
fn is_valid_time(value: &str) -> bool {
    if matches!(value, "today" | "yesterday" | "now") {
        return true;
    }

    if let Some(rest) = value.strip_prefix('-') {
        let (digits, unit) = rest.split_at(rest.len().saturating_sub(1));
        return matches!(unit, "s" | "m" | "h" | "d" | "w")
            && !digits.is_empty()
            && digits.chars().all(|c| c.is_ascii_digit());
    }

    if chrono::NaiveDate::parse_from_str(value, "%Y-%m-%d").is_ok() {
        return true;
    }

    [
        "%Y-%m-%d %H:%M:%S",
        "%Y-%m-%d %H:%M",
        "%Y-%m-%dT%H:%M:%S",
        "%Y-%m-%dT%H:%M",
    ]
    .iter()
    .any(|format| chrono::NaiveDateTime::parse_from_str(value, format).is_ok())
}

/// 整理日志正文：脱敏 → 按字节上限截断
///
/// ANSI 颜色序列原样保留（journal 里本来就是带转义码的字节），由前端解析渲染；
/// 下载时前端会剥掉转义码输出纯文本。
fn sanitize_message(message: &str, limit: usize) -> (String, bool) {
    let masked = mask_sensitive_text(message);

    if masked.len() <= limit {
        return (masked, false);
    }

    // 按字符边界回退，避免截断 UTF-8
    let mut end = limit;
    while end > 0 && !masked.is_char_boundary(end) {
        end -= 1;
    }

    (format!("{}{}", &masked[..end], TRUNCATED_SUFFIX), true)
}

/// 需要脱敏的键名（按 ASCII 大小写不敏感匹配）
const MASKED_KEYS: [&str; 11] = [
    "password",
    "passwd",
    "secret",
    "secret_key",
    "secret_access_key",
    "access_key_id",
    "access_key_secret",
    "token",
    "authorization",
    "api_key",
    "apikey",
];

/// 连接串中的键值分隔与值结束符
fn is_value_delimiter(byte: u8) -> bool {
    matches!(
        byte,
        b' ' | b'\t' | b'\n' | b'\r' | b'&' | b',' | b';' | b'"' | b'\'' | b'}' | b')' | b']'
    )
}

/// 对日志正文做脱敏：连接串口令与敏感键值
fn mask_sensitive_text(input: &str) -> String {
    let masked = mask_url_credentials(input);
    mask_key_values(&masked)
}

/// `scheme://user:password@host` → `scheme://user:***@host`
fn mask_url_credentials(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut cursor = 0;

    while cursor < input.len() {
        if input[cursor..].starts_with("://") {
            out.push_str("://");
            cursor += 3;

            let rest = &input[cursor..];
            let authority_end = rest.find(['/', ' ', '"', '\'', ',']).unwrap_or(rest.len());
            let authority = &rest[..authority_end];

            match (authority.find(':'), authority.find('@')) {
                (Some(colon), Some(at)) if colon < at => {
                    out.push_str(&authority[..=colon]);
                    out.push_str("***");
                    out.push_str(&authority[at..]);
                },
                _ => out.push_str(authority),
            }

            cursor += authority_end;
            continue;
        }

        let ch = input[cursor..].chars().next().unwrap_or_default();
        out.push(ch);
        cursor += ch.len_utf8();
    }

    out
}

/// 把 `key=value` / `"key": "value"` 形式的值替换为 `***`
fn mask_key_values(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut cursor = 0;

    'outer: while cursor < input.len() {
        for key in MASKED_KEYS {
            let Some(prefix) = input.get(cursor..cursor + key.len()) else {
                continue;
            };
            if !prefix.eq_ignore_ascii_case(key) {
                continue;
            }
            if preceded_by_word_char(input, cursor) {
                continue;
            }

            let Some(value_start) = value_start(input, cursor + key.len()) else {
                continue;
            };
            let value_end = value_end(input, value_start);
            if value_end == value_start {
                continue;
            }

            out.push_str(&input[cursor..value_start]);
            out.push_str("***");
            cursor = value_end;
            continue 'outer;
        }

        let ch = input[cursor..].chars().next().unwrap_or_default();
        out.push(ch);
        cursor += ch.len_utf8();
    }

    out
}

/// 跳过 `=` / `:` 与空白引号，返回值的起始位置
///
/// 同时兼容 `password=xxx`、`"password": "xxx"`、`Password: xxx` 三种写法。
fn value_start(input: &str, from: usize) -> Option<usize> {
    let bytes = input.as_bytes();
    let mut cursor = skip_ignorable(input, from);

    // 键名可能被引号包裹：`"key": "value"`
    if matches!(bytes.get(cursor), Some(b'"') | Some(b'\'')) {
        cursor = skip_ignorable(input, cursor + 1);
    }

    match bytes.get(cursor) {
        Some(b'=') | Some(b':') => cursor += 1,
        _ => return None,
    }

    cursor = skip_ignorable(input, cursor);

    match bytes.get(cursor) {
        Some(b'"') | Some(b'\'') => cursor += 1,
        _ => {},
    }

    input.is_char_boundary(cursor).then_some(cursor)
}

/// 跳过 ASCII 空白
fn skip_whitespace(input: &str, from: usize) -> usize {
    let mut cursor = from;
    while cursor < input.len() && input.as_bytes()[cursor].is_ascii_whitespace() {
        cursor += 1;
    }
    cursor
}

/// 跳过空白与 ANSI 转义序列
///
/// 日志正文带着 tracing 的着色转义（`\u{1b}[2m=\u{1b}[0m` 这种连分隔符都被包裹），
/// 扫描键值对时要把它们当作透明，否则 `password=xxx` 会整条漏掉。
fn skip_ignorable(input: &str, from: usize) -> usize {
    let mut cursor = from;

    loop {
        let after_space = skip_whitespace(input, cursor);
        let next = escape_end(input, after_space).unwrap_or(after_space);

        if next == cursor {
            return cursor;
        }
        cursor = next;
    }
}

/// 若 `from` 处是 ANSI 转义序列，返回它之后的字节位置
fn escape_end(input: &str, from: usize) -> Option<usize> {
    let bytes = input.as_bytes();
    if bytes.get(from) != Some(&ANSI_ESCAPE) {
        return None;
    }

    // ESC + 单字符（如 ESC ( B）
    if bytes.get(from + 1) != Some(&b'[') {
        return Some((from + 2).min(bytes.len()));
    }

    // CSI：参数/中间字节之后是 0x40..=0x7e 的终止字节
    let mut cursor = from + 2;
    while let Some(byte) = bytes.get(cursor) {
        cursor += 1;
        if (0x40..=0x7e).contains(byte) {
            return Some(cursor);
        }
    }

    // 序列被截断：当作一直延伸到结尾
    Some(bytes.len())
}

/// 键名前一个「可见」字符是否为词字符
fn preceded_by_word_char(input: &str, key_start: usize) -> bool {
    let Some(index) = key_start.checked_sub(1) else {
        return false;
    };
    let Some(&prev) = input.as_bytes().get(index) else {
        return false;
    };

    if !(prev.is_ascii_alphanumeric() || prev == b'_') {
        return false;
    }

    // 前一个字符是转义序列的终止字母时，回到序列之前再看
    !ends_with_escape(input, key_start)
}

/// `input[..end]` 是否恰好以一个完整的 ANSI 序列结尾
fn ends_with_escape(input: &str, end: usize) -> bool {
    let Some(escape_at) = input[..end].rfind(ANSI_ESCAPE as char) else {
        return false;
    };

    escape_end(input, escape_at) == Some(end)
}

/// 返回值的结束位置；`Bearer xxx` 这类带认证方案的值会连同令牌一起覆盖
fn value_end(input: &str, from: usize) -> usize {
    let end = token_end(input, from);
    let token = &input[from..end];

    if token.eq_ignore_ascii_case("bearer") || token.eq_ignore_ascii_case("basic") {
        let next = skip_whitespace(input, end);
        if next > end && next < input.len() {
            return token_end(input, next);
        }
    }

    end
}

/// 返回下一个分隔符的位置
fn token_end(input: &str, from: usize) -> usize {
    let mut cursor = from;
    while cursor < input.len() && !is_value_delimiter(input.as_bytes()[cursor]) {
        cursor += 1;
    }

    while cursor > from && !input.is_char_boundary(cursor) {
        cursor -= 1;
    }

    cursor
}

#[cfg(test)]
mod tests {
    use super::*;

    fn record(priority: u8, cursor: &str) -> JournalRecord {
        JournalRecord {
            cursor: cursor.to_string(),
            timestamp_millis: 0,
            priority,
            unit: "rust-web-template.service".to_string(),
            pid: None,
            message: String::new(),
        }
    }

    #[test]
    fn select_records_filters_by_priority_and_keeps_latest() {
        let records = vec![record(6, "info"), record(3, "error"), record(4, "warn")];
        let (selected, has_more) = select_records(records, 4, 1, 3);

        assert_eq!(selected.len(), 1);
        assert_eq!(selected[0].cursor, "warn");
        assert!(has_more);
    }

    #[test]
    fn select_records_does_not_report_more_when_all_records_fit() {
        let records = vec![record(6, "info"), record(4, "warn")];
        let (selected, has_more) = select_records(records, 6, 10, 20);

        assert_eq!(selected.len(), 2);
        assert!(!has_more);
    }

    #[test]
    fn time_whitelist_accepts_relative_and_absolute() {
        for value in [
            "-15m",
            "-2h",
            "-1d",
            "today",
            "yesterday",
            "2026-10-07",
            "2026-10-07 09:30",
            "2026-10-07 09:30:00",
        ] {
            assert!(is_valid_time(value), "{value} 应当被认为合法");
        }
    }

    #[test]
    fn time_whitelist_rejects_other_input() {
        for value in [
            "--recursive",
            "-1y",
            "--since",
            "2026-13-01",
            "1h",
            "now -1h",
            "2026/10/07",
        ] {
            assert!(!is_valid_time(value), "{value} 应当被拒绝");
        }
    }

    #[test]
    fn masks_connection_string_credentials() {
        let masked = mask_sensitive_text(
            "postgres://admin:admin@example.com@localhost:6432/rust_web_template",
        );
        assert_eq!(
            masked,
            "postgres://admin:***@example.com@localhost:6432/rust_web_template"
        );
    }

    #[test]
    fn masks_key_values() {
        assert_eq!(
            mask_sensitive_text("password=KZAkrQkW5HiqQ79A host=smtp.exmail.qq.com"),
            "password=*** host=smtp.exmail.qq.com"
        );
        assert_eq!(
            mask_sensitive_text(r#"{"secret_access_key": "qcyTCUPbsNrlEAm1", "bucket": "b"}"#),
            r#"{"secret_access_key": "***", "bucket": "b"}"#
        );
        assert_eq!(
            mask_sensitive_text("Authorization: Bearer abc.def"),
            "Authorization: ***"
        );
    }

    #[test]
    fn keeps_plain_messages_untouched() {
        let message =
            "request{id=01M4A56JKABJXDHH8D33NGD08S method=GET uri=/admin/dashboard/realtime}";
        assert_eq!(mask_sensitive_text(message), message);
    }

    #[test]
    fn keeps_ansi_but_masks_colored_values() {
        let (message, truncated) = sanitize_message("\u{1b}[32mpassword=KZAkrQkW\u{1b}[0m", 1024);
        // 转义序列原样保留给前端渲染，值被脱敏（连值里的着色一起被吃掉）
        assert_eq!(message, "\u{1b}[32mpassword=***");
        assert!(!truncated);
    }

    #[test]
    fn masks_values_whose_separator_is_colored() {
        // tracing 会把 `=` 本身也着色，脱敏必须跳过转义码才看得到分隔符
        let (message, _) =
            sanitize_message("\u{1b}[2mpassword\u{1b}[2m=\u{1b}[0m\"KZAkrQkW\"", 1024);
        assert_eq!(message, "\u{1b}[2mpassword\u{1b}[2m=\u{1b}[0m\"***\"");
    }

    #[test]
    fn truncates_message_on_char_boundary() {
        let message = "中文日志内容，用于确认截断不会切坏字符";
        let (truncated, is_truncated) = sanitize_message(message, 10);
        assert!(is_truncated);
        let body = truncated.trim_end_matches(TRUNCATED_SUFFIX);
        // 10 字节落在第 4 个汉字中间，应回退到 9 字节
        assert_eq!(body, "中文日");
        assert!(truncated.ends_with(TRUNCATED_SUFFIX));
    }

    #[test]
    fn keeps_short_message_without_truncation() {
        let (message, is_truncated) = sanitize_message("短日志", 64);
        assert!(!is_truncated);
        assert_eq!(message, "短日志");
    }
}
