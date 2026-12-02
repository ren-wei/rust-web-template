//! 系统认证服务输出定义

use serde::Serialize;

use crate::admin::sys_menu_service::output::MenuRoute;

/// 认证输出
#[derive(Clone, Debug, Serialize)]
pub struct AuthOutput {
    pub token: String,
    // 为了复用 rust-web-template-nestjs 前端，暂时弃用
    // pub access_token: String,
    pub refresh_token: String,
}

/// 用户信息输出
#[derive(Debug, Serialize)]
pub struct UserInfoOutput {
    #[serde(rename = "userId")]
    pub user_id: String,
    #[serde(rename = "userName")]
    pub user_name: String,
    pub roles: Vec<String>,
}

/// 用户路由输出
#[derive(Debug, Serialize)]
pub struct UserRoute {
    pub routes: Vec<MenuRoute>,
    pub home: String,
}

/// 登录校验用户与域信息（用户+所属域名称）
#[derive(Debug)]
pub struct UserWithDomainAndOrgOutput {
    pub id: String,
    pub domain: String,
    pub username: String,
    pub password: String,
    pub nick_name: String,
    pub avatar: Option<String>,
    pub domain_code: String,
    pub domain_name: String,
}
