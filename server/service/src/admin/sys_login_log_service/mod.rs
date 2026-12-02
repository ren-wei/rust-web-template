//! 登录日志服务模块
//! 使用依赖注入和端口-适配器模式进行依赖隔离
//!
//! 提供后台登录日志的分页查询功能

mod adapters;
mod errors;
pub mod input;
pub mod output;
mod ports;
mod service;

// 导出主要类型
pub use adapters::SysLoginLogRepositoryAdapter;
pub use errors::LoginLogError;
pub use output::SysLoginLogModel;
pub use ports::SysLoginLogRepositoryPort;
pub use service::{SysLoginLogService, TLoginLogService};

/// 创建默认的登录日志服务实例
/// 使用具体的适配器实现
pub fn create_default_login_log_service() -> SysLoginLogService {
    SysLoginLogService::new(Box::new(SysLoginLogRepositoryAdapter::new()))
}
