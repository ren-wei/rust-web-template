//! 系统认证服务模块
//! 使用依赖注入和端口-适配器模式进行依赖隔离
//!
//! 提供后台管理员的账号密码登录与用户路由查询功能

mod adapters;
pub mod context;
mod errors;
pub mod input;
pub mod output;
mod ports;
mod service;

// 导出主要类型
pub use adapters::{LoginAttemptAdapter, SysAuthRepositoryAdapter};
pub use errors::AuthError;
pub use ports::SysAuthRepositoryPort;
pub use service::{SysAuthService, TAuthService, auth_login_listener, jwt_created_listener};

/// 创建默认的系统认证服务实例
/// 使用具体的适配器实现
pub fn create_default_auth_service() -> SysAuthService {
    SysAuthService::new(
        Box::new(SysAuthRepositoryAdapter::new()),
        Box::new(LoginAttemptAdapter::new()),
    )
}
