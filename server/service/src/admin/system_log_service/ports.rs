//! 系统日志服务端口定义

use async_trait::async_trait;

use super::errors::SystemLogError;

/// 单次 journal 读取请求
///
/// 进入适配器前，单元、时间、关键词、行数都已在服务层按白名单/格式校验过，
/// 适配器只负责拼参数并执行 `journalctl`。
#[derive(Debug, Clone)]
pub struct JournalRequest {
    /// systemd 单元名（已确认在配置白名单内）
    pub unit: String,
    /// 最低优先级 0..=7
    pub priority: u8,
    /// `journalctl --grep` 关键词
    pub keyword: Option<String>,
    /// `journalctl --since`
    pub since: Option<String>,
    /// `journalctl --until`
    pub until: Option<String>,
    /// 实际向 journalctl 请求的行数
    ///
    /// journalctl 对 stdout 行统一记为 INFO，级别只能从正文里恢复，
    /// 因此先多取一些再过滤，避免 WARNING / ERROR 被 INFO 日志挤掉。
    pub fetch_lines: u32,
    /// 增量游标，存在时只读取该游标之后的记录
    pub cursor: Option<String>,
    /// 单次查询超时（秒）
    pub timeout_seconds: u64,
}

/// journal 中的一条原始记录
#[derive(Debug, Clone)]
pub struct JournalRecord {
    /// journal 游标，用于下一次增量读取
    pub cursor: String,
    /// 记录时间（毫秒时间戳）
    pub timestamp_millis: i64,
    /// 优先级 0..=7
    pub priority: u8,
    /// 产生日志的 systemd 单元
    pub unit: String,
    /// 进程号
    pub pid: Option<i64>,
    /// 日志正文（未脱敏、未截断）
    pub message: String,
}

/// systemd journal 读取端口
#[async_trait]
pub trait JournalReaderPort: Send + Sync {
    /// 读取日志；失败时由适配器在出错点记录详细日志并返回笼统错误
    async fn read(&self, request: JournalRequest) -> Result<Vec<JournalRecord>, SystemLogError>;
}
