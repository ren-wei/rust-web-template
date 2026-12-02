//! 定时任务执行记录 API。

use std::sync::Arc;

use axum::{Extension, extract::Query};
use serde::{Deserialize, Serialize};
use server_core::web::{error::AppError, page::PageRequest, res::Res};
use server_service::admin::{
    ScheduledTaskRecordFilter, ScheduledTaskRecordOutput, ScheduledTaskRecordPageRequest,
    ScheduledTaskRecordService, TScheduledTaskRecordService,
};
use utoipa::{IntoParams, ToSchema};
use validator::Validate;

/// 定时任务执行记录查询参数。
#[derive(Debug, Deserialize, Validate, IntoParams, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ListScheduledTaskRecordsQuery {
    /// 当前页码，默认 1。
    pub current: Option<u64>,
    /// 每页大小，默认 10。
    pub size: Option<u64>,
    /// 任务名称，支持模糊匹配。
    pub task_name: Option<String>,
    /// 执行结果：success / failed。
    pub status: Option<String>,
}

/// 定时任务执行记录响应。
#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct AdminScheduledTaskRecordResponse {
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
    pub metrics: Option<serde_json::Value>,
    /// 记录创建时间（时间戳，毫秒）。
    pub created_at: u64,
}

/// 定时任务执行记录分页响应。
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct AdminScheduledTaskRecordPageResponse {
    pub current: u64,
    pub size: u64,
    pub total: u64,
    pub records: Vec<AdminScheduledTaskRecordResponse>,
}

/// 定时任务执行记录分页 API 响应包装。
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct AdminScheduledTaskRecordPageApiResponse {
    pub data: Option<AdminScheduledTaskRecordPageResponse>,
}

impl From<ScheduledTaskRecordOutput> for AdminScheduledTaskRecordResponse {
    fn from(output: ScheduledTaskRecordOutput) -> Self {
        Self {
            id: output.id,
            task_name: output.task_name,
            started_at: output.started_at,
            completed_at: output.completed_at,
            duration_ms: output.duration_ms,
            status: output.status,
            error_message: output.error_message,
            metrics: output.metrics,
            created_at: output.created_at,
        }
    }
}

fn default_page(current: Option<u64>, size: Option<u64>) -> PageRequest {
    PageRequest {
        current: current.unwrap_or(1),
        size: size.unwrap_or(10),
    }
}

#[utoipa::path(
    get,
    path = "/admin/scheduled-task/records",
    params(ListScheduledTaskRecordsQuery),
    responses(
        (status = 200, description = "定时任务执行记录分页列表", body = AdminScheduledTaskRecordPageApiResponse)
    ),
    summary = "定时任务执行记录分页列表",
    tag = "admin/scheduled-task"
)]
/// 分页查询定时任务执行记录。
pub async fn list_scheduled_task_records(
    Query(query): Query<ListScheduledTaskRecordsQuery>,
    Extension(service): Extension<Arc<ScheduledTaskRecordService>>,
) -> Result<Res<AdminScheduledTaskRecordPageResponse>, AppError> {
    let page = service
        .list_records(ScheduledTaskRecordPageRequest {
            page_details: default_page(query.current, query.size),
            filter: ScheduledTaskRecordFilter {
                task_name: query.task_name,
                status: query.status,
            },
        })
        .await?;

    Ok(Res::new_data(AdminScheduledTaskRecordPageResponse {
        current: page.current,
        size: page.size,
        total: page.total,
        records: page.records.into_iter().map(Into::into).collect(),
    }))
}

pub mod openapi {
    use utoipa::OpenApi;

    use super::*;

    #[derive(OpenApi)]
    #[openapi(
        paths(super::list_scheduled_task_records),
        components(
            schemas(
                ListScheduledTaskRecordsQuery,
                AdminScheduledTaskRecordResponse,
                AdminScheduledTaskRecordPageResponse,
                AdminScheduledTaskRecordPageApiResponse
            )
        ),
        tags((name = "admin/scheduled-task", description = "管理后台 - 定时任务执行记录"))
    )]
    pub struct ScheduledTaskOpenApi;

    #[allow(dead_code)]
    pub fn openapi() -> utoipa::openapi::OpenApi {
        ScheduledTaskOpenApi::openapi()
    }
}
