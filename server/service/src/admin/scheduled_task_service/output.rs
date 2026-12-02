//! 定时任务执行记录服务输出。

use serde::Serialize;
use serde_json::Value;
use server_model::entities::tb_scheduled_task_record::Model;

fn utc_timestamp_millis(value: chrono::NaiveDateTime) -> u64 {
    value.and_utc().timestamp_millis() as u64
}

/// 定时任务执行记录。
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ScheduledTaskRecordOutput {
    pub id: i32,
    pub task_name: String,
    /// 执行开始时间（时间戳，毫秒）。
    pub started_at: u64,
    /// 执行结束时间（时间戳，毫秒）。
    pub completed_at: u64,
    /// 执行耗时（毫秒）。
    pub duration_ms: i64,
    /// 执行结果：success / failed。
    pub status: String,
    pub error_message: Option<String>,
    /// 本轮统计指标（JSON 对象，键因任务而异）。
    pub metrics: Option<Value>,
    /// 记录创建时间（时间戳，毫秒）。
    pub created_at: u64,
}

impl From<Model> for ScheduledTaskRecordOutput {
    fn from(model: Model) -> Self {
        Self {
            id: model.id,
            task_name: model.task_name,
            started_at: utc_timestamp_millis(model.started_at),
            completed_at: utc_timestamp_millis(model.completed_at),
            duration_ms: model.duration_ms,
            status: model.status,
            error_message: model.error_message,
            metrics: model.metrics,
            created_at: utc_timestamp_millis(model.created_at),
        }
    }
}
