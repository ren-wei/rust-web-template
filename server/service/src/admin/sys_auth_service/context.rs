//! 系统认证服务上下文定义

use server_constant::definition::Audience;

/// 登录上下文
#[derive(Clone, Debug)]
pub struct LoginContext {
    pub client_ip: String,
    pub client_port: Option<i32>,
    pub address: String,
    pub user_agent: String,
    pub request_id: String,
    pub audience: Audience,
    pub login_type: String,
    pub domain: String,
}
