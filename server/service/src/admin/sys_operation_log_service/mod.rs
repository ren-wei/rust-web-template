//! 操作日志服务模块
//! 使用依赖注入和端口-适配器模式进行依赖隔离
//!
//! 提供后台操作日志的分页查询与事件落库功能

mod adapters;
mod errors;
pub mod input;
pub mod output;
mod ports;
mod service;

// 导出主要类型
pub use adapters::SysOperationLogRepositoryAdapter;
pub use errors::OperationLogError;
pub use output::SysOperationLogModel;
pub use ports::SysOperationLogRepositoryPort;
pub use service::{SysOperationLogService, TOperationLogService, sys_operation_log_listener};

/// 创建默认的操作日志服务实例
/// 使用具体的适配器实现
pub fn create_default_operation_log_service() -> SysOperationLogService {
    SysOperationLogService::new(Box::new(SysOperationLogRepositoryAdapter::new()))
}
