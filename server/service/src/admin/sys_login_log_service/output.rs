//! 登录日志服务输出定义

use serde::Serialize;
use server_model::entities::sys_login_log::Model as SysLoginLogEntity;

fn local_timestamp_millis(value: chrono::NaiveDateTime) -> u64 {
    value
        .and_local_timezone(chrono::Local)
        .single()
        .map(|datetime| datetime.timestamp_millis() as u64)
        .unwrap_or_else(|| value.and_utc().timestamp_millis() as u64)
}

/// 登录日志列表行输出
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SysLoginLogModel {
    pub id: i32,
    pub user_id: String,
    pub username: String,
    pub domain: String,
    /// 登录时间（时间戳，毫秒）
    pub login_time: u64,
    pub ip: String,
    pub port: Option<i32>,
    pub address: String,
    pub user_agent: String,
    pub request_id: String,
    pub r#type: String,
    /// 创建时间（时间戳，毫秒）
    pub created_at: u64,
    pub created_by: String,
    pub result: String,
    pub fail_reason: Option<String>,
}

impl From<SysLoginLogEntity> for SysLoginLogModel {
    fn from(entity: SysLoginLogEntity) -> Self {
        Self {
            id: entity.id,
            user_id: entity.user_id,
            username: entity.username,
            domain: entity.domain,
            login_time: local_timestamp_millis(entity.login_time),
            ip: entity.ip,
            port: entity.port,
            address: entity.address,
            user_agent: entity.user_agent,
            request_id: entity.request_id,
            r#type: entity.r#type,
            created_at: local_timestamp_millis(entity.created_at),
            created_by: entity.created_by,
            result: entity.result,
            fail_reason: entity.fail_reason,
        }
    }
}
