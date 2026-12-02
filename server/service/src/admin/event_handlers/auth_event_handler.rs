use server_core::web::error::AppError;

use crate::{
    admin::events::{access_token_event::AccessTokenEvent, login_log_event::LoginLogEvent},
    helper::db_helper,
    project_error,
};

/// 登录结果
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LoginResult {
    /// 登录成功
    Success,
    /// 登录失败
    Failed,
}

impl LoginResult {
    pub fn as_str(self) -> &'static str {
        match self {
            LoginResult::Success => "success",
            LoginResult::Failed => "failed",
        }
    }
}

#[derive(Clone)]
pub struct AuthEvent {
    pub user_id: String,
    pub username: String,
    pub domain: String,
    /// 登录成功时存在，失败时为空
    pub access_token: Option<String>,
    pub refresh_token: Option<String>,
    pub client_ip: String,
    pub client_port: Option<i32>,
    pub address: String,
    pub user_agent: String,
    pub request_id: String,
    pub login_type: String,
    pub result: LoginResult,
    pub fail_reason: Option<String>,
}

pub struct AuthEventHandler;

impl AuthEventHandler {
    /// 处理登录事件：成功与失败都会写入登录日志，仅成功时写入访问令牌。
    /// 两个写入互相独立，任一失败只记录错误，不影响另一个。
    pub async fn handle_login(event: AuthEvent) -> Result<(), AppError> {
        let db = db_helper::get_admin_db_connection().await?;

        let login_log_event = LoginLogEvent {
            user_id: event.user_id.clone(),
            username: event.username.clone(),
            domain: event.domain.clone(),
            ip: event.client_ip.clone(),
            port: event.client_port,
            address: event.address.clone(),
            user_agent: event.user_agent.clone(),
            request_id: event.request_id.clone(),
            login_type: event.login_type.clone(),
            result: event.result.as_str().to_string(),
            fail_reason: event.fail_reason.clone(),
        };

        if let Err(e) = login_log_event.handle(db).await {
            project_error!("Failed to write login log: {:?}", e);
        }

        if let (Some(access_token), Some(refresh_token)) =
            (event.access_token.clone(), event.refresh_token.clone())
        {
            let access_token_event = AccessTokenEvent {
                access_token,
                refresh_token,
                user_id: event.user_id,
                username: event.username,
                domain: event.domain,
                ip: event.client_ip,
                port: event.client_port,
                address: event.address.clone(),
                user_agent: event.user_agent,
                request_id: event.request_id,
                login_type: event.login_type,
            };

            if let Err(e) = access_token_event.handle(db).await {
                project_error!("Failed to write access token: {:?}", e);
            }
        }

        Ok(())
    }
}
