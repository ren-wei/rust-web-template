//! 系统认证服务适配器

mod login_attempt_adapter;
mod sys_auth_repository_adapter;

pub use login_attempt_adapter::LoginAttemptAdapter;
pub use sys_auth_repository_adapter::SysAuthRepositoryAdapter;
