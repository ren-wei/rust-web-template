//! 定时任务执行记录服务。

mod adapters;
mod errors;
pub mod input;
pub mod output;
mod ports;
mod service;

pub use adapters::ScheduledTaskRepositoryAdapter;
pub use errors::ScheduledTaskError;
pub use input::{ScheduledTaskRecordFilter, ScheduledTaskRecordPageRequest};
pub use output::ScheduledTaskRecordOutput;
pub use ports::ScheduledTaskRepositoryPort;
pub use service::{ScheduledTaskRecordService, TScheduledTaskRecordService};

/// 创建默认的定时任务执行记录服务。
pub fn create_default_scheduled_task_record_service() -> ScheduledTaskRecordService {
    ScheduledTaskRecordService::new(Box::new(ScheduledTaskRepositoryAdapter::new()))
}
