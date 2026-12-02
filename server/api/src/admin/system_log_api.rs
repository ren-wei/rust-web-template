//! 系统服务器日志 API（journalctl 只读）

use std::sync::Arc;

use axum::extract::{Extension, Query};
use serde::{Deserialize, Serialize};
use server_core::web::{error::AppError, res::Res};
use server_service::admin::{SystemLogQuery, SystemLogService, TSystemLogService};

/// 服务器日志查询条件
#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ListSystemLogsQuery {
    /// systemd 单元名，必须在配置白名单内；缺省用白名单第一个
    pub unit: Option<String>,
    /// 最低级别 0..=7（0=EMERG，3=ERROR，4=WARNING，6=INFO，7=DEBUG），缺省 4
    pub priority: Option<u8>,
    /// 关键词（按正则匹配），最长 128 字符
    pub keyword: Option<String>,
    /// 起始时间：`-15m` / `-2h` / `-1d` 等相对时间，或 `YYYY-MM-DD[ HH:MM[:SS]]` / `today` / `yesterday`
    pub since: Option<String>,
    /// 结束时间，格式同 `since`
    pub until: Option<String>,
    /// 返回行数，缺省取配置
    pub lines: Option<u32>,
    /// 增量游标：传入时忽略时间范围，只返回该游标之后的记录
    pub cursor: Option<String>,
}

impl From<ListSystemLogsQuery> for SystemLogQuery {
    fn from(query: ListSystemLogsQuery) -> Self {
        Self {
            unit: query.unit,
            priority: query.priority,
            keyword: query.keyword,
            since: query.since,
            until: query.until,
            lines: query.lines,
            cursor: query.cursor,
        }
    }
}

// ==================== 响应定义 ====================

/// 系统日志行响应
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SystemLogEntryResponse {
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

impl From<server_service::admin::SystemLogEntry> for SystemLogEntryResponse {
    fn from(entry: server_service::admin::SystemLogEntry) -> Self {
        Self {
            cursor: entry.cursor,
            timestamp: entry.timestamp,
            priority: entry.priority,
            level: entry.level,
            unit: entry.unit,
            pid: entry.pid,
            message: entry.message,
            truncated: entry.truncated,
        }
    }
}

/// 系统日志查询结果响应
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SystemLogPageResponse {
    /// 日志列表（按时间正序）
    pub entries: Vec<SystemLogEntryResponse>,
    /// 最后一条的游标，供下一次增量拉取
    pub cursor: Option<String>,
    /// 是否触达行数上限（可能还有更多）
    pub has_more: bool,
    /// 可查看的单元白名单
    pub available_units: Vec<String>,
    /// 本次实际查询的单元
    pub unit: String,
}

impl From<server_service::admin::SystemLogPage> for SystemLogPageResponse {
    fn from(page: server_service::admin::SystemLogPage) -> Self {
        Self {
            entries: page.entries.into_iter().map(Into::into).collect(),
            cursor: page.cursor,
            has_more: page.has_more,
            available_units: page.available_units,
            unit: page.unit,
        }
    }
}

// ==================== 接口 ====================

pub struct SystemLogApi;

impl SystemLogApi {
    /// 查询服务器 systemd journal 日志（只读）
    pub async fn list_system_logs(
        Query(query): Query<ListSystemLogsQuery>,
        Extension(service): Extension<Arc<SystemLogService>>,
    ) -> Result<Res<SystemLogPageResponse>, AppError> {
        let page = service.list_system_logs(query.into()).await?;

        Ok(Res::new_data(page.into()))
    }
}
