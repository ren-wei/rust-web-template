//! 系统日志服务模块
//!
//! 读取服务器 systemd journal（journalctl）供后台排查问题：
//! 只读、按配置白名单限定单元、不提供任何写操作。

mod adapters;
mod errors;
pub mod input;
pub mod output;
mod ports;
mod service;

pub use adapters::JournalctlAdapter;
pub use errors::SystemLogError;
pub use ports::{JournalReaderPort, JournalRecord, JournalRequest};
pub use service::{SystemLogService, TSystemLogService};

/// 创建默认的系统日志服务实例
pub fn create_default_system_log_service() -> SystemLogService {
    SystemLogService::new(Box::new(JournalctlAdapter::new()))
}
