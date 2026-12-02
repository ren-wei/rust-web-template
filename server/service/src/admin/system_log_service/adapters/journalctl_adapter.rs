//! journalctl 适配器
//!
//! 只读、固定参数：不经过 shell，参数一律以数组形式传给 `journalctl`；
//! 单元与时间参数进到这里之前已在服务层按白名单/格式校验过。

use std::time::Duration;

use async_trait::async_trait;
use serde_json::Value;
use server_global::project_error;
use tokio::process::Command;

use crate::admin::system_log_service::errors::SystemLogError;
use crate::admin::system_log_service::ports::{JournalReaderPort, JournalRecord, JournalRequest};

/// journalctl 可执行文件
const JOURNALCTL: &str = "journalctl";

/// systemd journal 读取适配器
pub struct JournalctlAdapter;

impl JournalctlAdapter {
    /// 创建新的 journalctl 适配器
    pub fn new() -> Self {
        Self
    }
}

impl Default for JournalctlAdapter {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl JournalReaderPort for JournalctlAdapter {
    async fn read(&self, request: JournalRequest) -> Result<Vec<JournalRecord>, SystemLogError> {
        let args = build_args(&request);
        let mut command = Command::new(JOURNALCTL);
        command.args(&args);
        command.kill_on_drop(true);

        let timeout = Duration::from_secs(request.timeout_seconds.max(1));
        let output = match tokio::time::timeout(timeout, command.output()).await {
            Ok(result) => result,
            Err(_) => {
                project_error!(
                    "journalctl query timed out: unit={}, lines={}, timeout={}s",
                    request.unit,
                    request.fetch_lines,
                    request.timeout_seconds
                );
                return Err(SystemLogError::Timeout);
            },
        };

        let output = match output {
            Ok(output) => output,
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => {
                project_error!("journalctl executable not found: {}", err);
                return Err(SystemLogError::Unavailable);
            },
            Err(err) => {
                project_error!("Failed to execute journalctl: {}", err);
                return Err(SystemLogError::CommandFailed);
            },
        };

        if !output.status.success() {
            project_error!(
                "journalctl exited with non-zero status: unit={}, status={}, args={:?}, stderr={}",
                request.unit,
                output.status,
                args,
                String::from_utf8_lossy(&output.stderr).trim()
            );
            return Err(SystemLogError::CommandFailed);
        }

        let stderr = String::from_utf8_lossy(&output.stderr);
        if output.stdout.is_empty() && !stderr.trim().is_empty() {
            project_error!(
                "journalctl produced no output but stderr is non-empty: unit={}, stderr={}",
                request.unit,
                stderr.trim()
            );
            return Err(SystemLogError::CommandFailed);
        }

        let stdout = String::from_utf8_lossy(&output.stdout);
        Ok(stdout.lines().filter_map(parse_record).collect())
    }
}

/// 组装 journalctl 参数
fn build_args(request: &JournalRequest) -> Vec<String> {
    let mut args = vec![
        "--no-pager".to_string(),
        "--output=json".to_string(),
        "--unit".to_string(),
        request.unit.clone(),
        "--lines".to_string(),
        request.fetch_lines.to_string(),
    ];

    if let Some(keyword) = &request.keyword {
        args.push("--grep".to_string());
        args.push(keyword.clone());
    }

    if let Some(cursor) = &request.cursor {
        args.push("--after-cursor".to_string());
        args.push(cursor.clone());
    } else {
        if let Some(since) = &request.since {
            args.push("--since".to_string());
            args.push(since.clone());
        }
        if let Some(until) = &request.until {
            args.push("--until".to_string());
            args.push(until.clone());
        }
    }

    args
}

/// 解析 `journalctl --output=json` 的一行
fn parse_record(line: &str) -> Option<JournalRecord> {
    let line = line.trim();
    if line.is_empty() {
        return None;
    }

    let value: Value = serde_json::from_str(line).ok()?;

    let cursor = value.get("__CURSOR").and_then(Value::as_str)?.to_string();
    let timestamp_millis = value
        .get("__REALTIME_TIMESTAMP")
        .and_then(json_u64)
        .map(|micros| (micros / 1000) as i64)
        .unwrap_or_default();
    let unit = value
        .get("_SYSTEMD_UNIT")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string();
    let pid = value.get("_PID").and_then(json_u64).map(|pid| pid as i64);
    let message = value.get("MESSAGE").map(json_text).unwrap_or_default();
    let journal_priority = value.get("PRIORITY").and_then(json_u64).unwrap_or(6).min(7) as u8;
    let priority = tracing_level(&message)
        .map(|level| level.min(journal_priority))
        .unwrap_or(journal_priority);

    Some(JournalRecord {
        cursor,
        timestamp_millis,
        priority,
        unit,
        pid,
        message,
    })
}

/// journalctl 的 JSON 字段大多是字符串形式的数字
fn json_u64(value: &Value) -> Option<u64> {
    match value {
        Value::Number(number) => number.as_u64(),
        Value::String(text) => text.parse().ok(),
        _ => None,
    }
}

/// `MESSAGE` 通常是字符串，非 UTF-8 时是字节数组
fn json_text(value: &Value) -> String {
    match value {
        Value::String(text) => text.clone(),
        Value::Array(items) => {
            let bytes: Vec<u8> = items
                .iter()
                .filter_map(|item| item.as_u64().map(|byte| byte as u8))
                .collect();
            String::from_utf8_lossy(&bytes).into_owned()
        },
        other => other.to_string(),
    }
}

/// 从 tracing 默认格式的正文里恢复级别。
///
/// `StandardOutput=journal` 的 stdout 行在 journal 里统一是 PRIORITY=6，
/// 真正的 ERROR / WARN 只体现在正文里（例如 `2026-... ERROR target: ...`），
/// 所以取正文第二个 token 识别；识别不到时回退到 journal 自己的 PRIORITY。
fn tracing_level(message: &str) -> Option<u8> {
    let plain = strip_ansi(message);
    let mut tokens = plain.split_whitespace();
    let _timestamp = tokens.next()?;

    match tokens.next()? {
        "EMERG" => Some(0),
        "ALERT" => Some(1),
        "CRIT" | "CRITICAL" => Some(2),
        "ERROR" | "ERR" => Some(3),
        "WARN" | "WARNING" => Some(4),
        "NOTICE" => Some(5),
        "INFO" => Some(6),
        "DEBUG" | "TRACE" => Some(7),
        _ => None,
    }
}

/// 去掉 ANSI 转义，供级别识别使用（正文本身仍原样返回给前端渲染）
fn strip_ansi(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut chars = input.chars().peekable();

    while let Some(ch) = chars.next() {
        if ch != '\u{1b}' {
            out.push(ch);
            continue;
        }

        match chars.peek().copied() {
            // CSI：ESC [ ... 终止字节（0x40..=0x7e）
            Some('[') => {
                chars.next();
                for next in chars.by_ref() {
                    if ('@'..='~').contains(&next) {
                        break;
                    }
                }
            },
            // OSC：ESC ] ... BEL 或 ESC \
            Some(']') => {
                chars.next();
                while let Some(next) = chars.next() {
                    if next == '\u{7}' {
                        break;
                    }
                    if next == '\u{1b}' && chars.peek() == Some(&'\\') {
                        chars.next();
                        break;
                    }
                }
            },
            // 其余 ESC 序列（如 ESC ( B）整体跳过
            Some(_) => {
                chars.next();
            },
            None => {},
        }
    }

    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn request() -> JournalRequest {
        JournalRequest {
            unit: "rust-web-template".to_string(),
            priority: 4,
            keyword: None,
            since: None,
            until: None,
            fetch_lines: 1000,
            cursor: None,
            timeout_seconds: 15,
        }
    }

    #[test]
    fn builds_default_args() {
        assert_eq!(
            build_args(&request()),
            vec![
                "--no-pager",
                "--output=json",
                "--unit",
                "rust-web-template",
                "--lines",
                "1000",
            ]
        );
    }

    #[test]
    fn builds_args_with_time_range_and_keyword() {
        let request = JournalRequest {
            keyword: Some("ERROR".to_string()),
            since: Some("-1h".to_string()),
            until: Some("2026-10-07 09:00:00".to_string()),
            ..request()
        };

        let args = build_args(&request);
        assert!(args.windows(2).any(|pair| pair == ["--grep", "ERROR"]));
        assert!(args.windows(2).any(|pair| pair == ["--since", "-1h"]));
        assert!(
            args.windows(2)
                .any(|pair| pair == ["--until", "2026-10-07 09:00:00"])
        );
    }

    #[test]
    fn cursor_replaces_time_range() {
        let request = JournalRequest {
            cursor: Some("s=abc;i=1".to_string()),
            since: Some("-1h".to_string()),
            ..request()
        };

        let args = build_args(&request);
        assert!(
            args.windows(2)
                .any(|pair| pair == ["--after-cursor", "s=abc;i=1"])
        );
        assert!(!args.iter().any(|arg| arg == "--since"));
    }

    #[test]
    fn parses_json_record() {
        let line = r#"{"__CURSOR":"s=abc;i=1","__REALTIME_TIMESTAMP":"1759737600123456","PRIORITY":"3","_SYSTEMD_UNIT":"rust-web-template.service","_PID":"998553","MESSAGE":"boom"}"#;
        let record = parse_record(line).expect("应当解析成功");

        assert_eq!(record.cursor, "s=abc;i=1");
        assert_eq!(record.timestamp_millis, 1_759_737_600_123);
        assert_eq!(record.priority, 3);
        assert_eq!(record.unit, "rust-web-template.service");
        assert_eq!(record.pid, Some(998553));
        assert_eq!(record.message, "boom");
    }

    #[test]
    fn parses_non_utf8_message_bytes() {
        let line = r#"{"__CURSOR":"c","MESSAGE":[230,181,139,232,175,149]}"#;
        let record = parse_record(line).expect("应当解析成功");

        assert_eq!(record.message, "测试");
    }

    #[test]
    fn recovers_tracing_level_from_ansi_message() {
        let line = r#"{"__CURSOR":"c","PRIORITY":"6","MESSAGE":"\u001b[2m2026-11-10T06:25:00Z\u001b[0m \u001b[31mERROR\u001b[0m target: boom"}"#;
        let record = parse_record(line).expect("应当解析成功");

        assert_eq!(record.priority, 3);
    }

    #[test]
    fn keeps_journal_priority_without_tracing_level() {
        let line = r#"{"__CURSOR":"c","PRIORITY":"4","MESSAGE":"plain text"}"#;
        let record = parse_record(line).expect("应当解析成功");

        assert_eq!(record.priority, 4);
    }

    #[test]
    fn parses_tracing_levels_after_stripping_ansi() {
        assert_eq!(
            tracing_level("2026-11-10T06:25:00Z  INFO target: ok"),
            Some(6)
        );
        assert_eq!(
            tracing_level("2026-11-10T06:25:00Z WARN target: slow"),
            Some(4)
        );
        assert_eq!(
            tracing_level("2026-11-10T06:25:00Z TRACE target: detail"),
            Some(7)
        );
        assert_eq!(tracing_level("plain text"), None);
    }

    #[test]
    fn skips_lines_without_cursor() {
        assert!(parse_record("not json").is_none());
        assert!(parse_record(r#"{"MESSAGE":"no cursor"}"#).is_none());
    }
}
