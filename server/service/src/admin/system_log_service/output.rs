//! 系统日志服务输出定义

use serde::Serialize;

/// journalctl 优先级转换为级别名
///
/// 应用 tracing 只有 ERROR/WARN/INFO/DEBUG/TRACE；`NOTICE` 仅可能来自 journal 外部单元。
pub fn level_of(priority: u8) -> &'static str {
    match priority {
        0 => "EMERG",
        1 => "ALERT",
        2 => "CRIT",
        3 => "ERROR",
        4 => "WARNING",
        5 => "NOTICE",
        6 => "INFO",
        _ => "DEBUG",
    }
}

/// 系统日志列表行输出
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SystemLogEntry {
    /// journal 游标
    pub cursor: String,
    /// 记录时间（毫秒时间戳）
    pub timestamp: i64,
    /// 优先级 0..=7
    pub priority: u8,
    /// 级别名
    pub level: String,
    /// 产生日志的 systemd 单元
    pub unit: String,
    /// 进程号
    pub pid: Option<i64>,
    /// 日志正文（已脱敏、超长截断，保留 ANSI 颜色转义由前端渲染）
    pub message: String,
    /// 正文是否被截断
    pub truncated: bool,
}

/// 系统日志查询结果
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SystemLogPage {
    /// 日志列表（按时间正序）
    pub entries: Vec<SystemLogEntry>,
    /// 最后一条的游标，供下一次增量拉取
    pub cursor: Option<String>,
    /// 是否触达行数上限（可能还有更多）
    pub has_more: bool,
    /// 可查看的单元白名单
    pub available_units: Vec<String>,
    /// 本次实际查询的单元
    pub unit: String,
}
