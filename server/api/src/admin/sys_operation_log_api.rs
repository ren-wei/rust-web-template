//! 系统操作日志 API

use std::sync::Arc;

use axum::extract::{Extension, Query};
use axum::response::Response;
use serde::{Deserialize, Serialize};
use server_core::web::{
    error::AppError,
    page::{PageRequest, PaginatedData},
    res::Res,
};
use server_service::admin::{
    OperationLogExportRequest, OperationLogFilter, OperationLogPageRequest, SysOperationLogService,
    TOperationLogService,
};

use super::sys_login_log_api::csv_response;

/// 操作日志列表查询
#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ListOperationLogsQuery {
    /// 当前页码，默认 1
    pub current: Option<u64>,
    /// 每页大小，默认 10
    pub size: Option<u64>,
    /// 关键词：操作人 / 域 / IP / User-Agent / 模块 / 描述 / URL
    pub keywords: Option<String>,
    /// 开始时间，`YYYY-MM-DD HH:MM:SS` 或 `YYYY-MM-DD`
    pub start_time: Option<String>,
    /// 结束时间，`YYYY-MM-DD HH:MM:SS` 或 `YYYY-MM-DD`
    pub end_time: Option<String>,
    /// 操作人
    pub username: Option<String>,
    /// 请求方法：POST / PUT / PATCH / DELETE
    pub method: Option<String>,
}

impl From<ListOperationLogsQuery> for OperationLogPageRequest {
    fn from(query: ListOperationLogsQuery) -> Self {
        Self {
            page_details: default_page(query.current, query.size),
            filter: OperationLogFilter {
                keywords: query.keywords,
                start_time: query.start_time,
                end_time: query.end_time,
                username: query.username,
                method: query.method,
            },
        }
    }
}

/// 操作日志导出查询
#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportOperationLogsQuery {
    /// 关键词：操作人 / 域 / IP / User-Agent / 模块 / 描述 / URL
    pub keywords: Option<String>,
    /// 开始时间，`YYYY-MM-DD HH:MM:SS` 或 `YYYY-MM-DD`
    pub start_time: Option<String>,
    /// 结束时间，`YYYY-MM-DD HH:MM:SS` 或 `YYYY-MM-DD`
    pub end_time: Option<String>,
    /// 操作人
    pub username: Option<String>,
    /// 请求方法：POST / PUT / PATCH / DELETE
    pub method: Option<String>,
    /// 最大导出行数，默认 10000
    pub limit: Option<u64>,
}

impl From<ExportOperationLogsQuery> for OperationLogExportRequest {
    fn from(query: ExportOperationLogsQuery) -> Self {
        Self {
            filter: OperationLogFilter {
                keywords: query.keywords,
                start_time: query.start_time,
                end_time: query.end_time,
                username: query.username,
                method: query.method,
            },
            limit: query.limit,
        }
    }
}

// ==================== 响应定义 ====================

/// 操作日志行响应
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SysOperationLogResponse {
    /// 日志ID
    pub id: i32,
    /// 操作人ID
    pub user_id: String,
    /// 操作人
    pub username: String,
    /// 所属域
    pub domain: String,
    /// 模块名称
    pub module_name: String,
    /// 操作描述
    pub description: String,
    /// 请求 ID
    pub request_id: String,
    /// 请求方法
    pub method: String,
    /// 请求 URL
    pub url: String,
    /// 客户端 IP
    pub ip: String,
    /// User-Agent
    pub user_agent: Option<String>,
    /// 查询参数
    pub params: Option<serde_json::Value>,
    /// 请求体
    pub body: Option<serde_json::Value>,
    /// 响应体
    pub response: Option<serde_json::Value>,
    /// 开始时间（毫秒时间戳）
    pub start_time: u64,
    /// 结束时间（毫秒时间戳）
    pub end_time: u64,
    /// 耗时（毫秒）
    pub duration: i32,
    /// 创建时间（毫秒时间戳）
    pub created_at: u64,
}

impl From<server_service::admin::SysOperationLogModel> for SysOperationLogResponse {
    fn from(model: server_service::admin::SysOperationLogModel) -> Self {
        Self {
            id: model.id,
            user_id: model.user_id,
            username: model.username,
            domain: model.domain,
            module_name: model.module_name,
            description: model.description,
            request_id: model.request_id,
            method: model.method,
            url: model.url,
            ip: model.ip,
            user_agent: model.user_agent,
            params: model.params,
            body: model.body,
            response: model.response,
            start_time: model.start_time,
            end_time: model.end_time,
            duration: model.duration,
            created_at: model.created_at,
        }
    }
}

pub struct SysOperationLogApi;

impl SysOperationLogApi {
    /// 操作日志分页列表
    pub async fn get_paginated_operation_logs(
        Query(query): Query<ListOperationLogsQuery>,
        Extension(service): Extension<Arc<SysOperationLogService>>,
    ) -> Result<Res<PaginatedData<SysOperationLogResponse>>, AppError> {
        let data = service.find_paginated_operation_logs(query.into()).await?;

        Ok(Res::new_data(PaginatedData {
            current: data.current,
            size: data.size,
            total: data.total,
            records: data.records.into_iter().map(Into::into).collect(),
        }))
    }

    /// 按当前筛选条件导出操作日志 CSV
    pub async fn export_operation_logs(
        Query(query): Query<ExportOperationLogsQuery>,
        Extension(service): Extension<Arc<SysOperationLogService>>,
    ) -> Result<Response, AppError> {
        let csv = service.export_operation_logs(query.into()).await?;

        Ok(csv_response("operation-logs.csv", csv))
    }
}

fn default_page(current: Option<u64>, size: Option<u64>) -> PageRequest {
    PageRequest {
        current: current.unwrap_or(1),
        size: size.unwrap_or(10),
    }
}
