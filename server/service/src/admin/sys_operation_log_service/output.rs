//! 操作日志服务输出定义

use serde::Serialize;
use serde_json::Value;
use server_model::entities::sys_operation_log::Model as SysOperationLogEntity;

fn local_timestamp_millis(value: chrono::NaiveDateTime) -> u64 {
    value
        .and_local_timezone(chrono::Local)
        .single()
        .map(|datetime| datetime.timestamp_millis() as u64)
        .unwrap_or_else(|| value.and_utc().timestamp_millis() as u64)
}

/// 兼容历史日志中的旧模块名称。
pub fn normalize_module_name(module_name: String) -> String {
    if module_name == "用户运营" {
        "用户管理".to_string()
    } else {
        module_name
    }
}

/// 操作日志列表行输出
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SysOperationLogModel {
    pub id: i32,
    pub user_id: String,
    pub username: String,
    pub domain: String,
    pub module_name: String,
    pub description: String,
    pub request_id: String,
    pub method: String,
    pub url: String,
    pub ip: String,
    pub user_agent: Option<String>,
    pub params: Option<Value>,
    pub body: Option<Value>,
    pub response: Option<Value>,
    /// 开始时间（时间戳，毫秒）
    pub start_time: u64,
    /// 结束时间（时间戳，毫秒）
    pub end_time: u64,
    /// 耗时（毫秒）
    pub duration: i32,
    /// 创建时间（时间戳，毫秒）
    pub created_at: u64,
}

impl From<SysOperationLogEntity> for SysOperationLogModel {
    fn from(entity: SysOperationLogEntity) -> Self {
        Self {
            id: entity.id,
            user_id: entity.user_id,
            username: entity.username,
            domain: entity.domain,
            module_name: normalize_module_name(entity.module_name),
            description: entity.description,
            request_id: entity.request_id,
            method: entity.method,
            url: entity.url,
            ip: entity.ip,
            user_agent: entity.user_agent,
            params: entity.params,
            body: entity.body,
            response: entity.response,
            start_time: local_timestamp_millis(entity.start_time),
            end_time: local_timestamp_millis(entity.end_time),
            duration: entity.duration,
            created_at: local_timestamp_millis(entity.created_at),
        }
    }
}
