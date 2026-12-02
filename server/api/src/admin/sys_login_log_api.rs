//! 系统登录日志 API

use std::sync::Arc;

use axum::extract::{Extension, Query};
use axum::response::{IntoResponse, Response};
use serde::{Deserialize, Serialize};
use server_core::web::{
    error::AppError,
    page::{PageRequest, PaginatedData},
    res::Res,
};
use server_service::admin::{
    LoginLogExportRequest, LoginLogFilter, LoginLogPageRequest, SysLoginLogService,
    TLoginLogService,
};

/// 登录日志列表查询
#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ListLoginLogsQuery {
    /// 当前页码，默认 1
    pub current: Option<u64>,
    /// 每页大小，默认 10
    pub size: Option<u64>,
    /// 关键词：账号 / 域 / IP / 地址 / User-Agent
    pub keywords: Option<String>,
    /// 开始时间，`YYYY-MM-DD HH:MM:SS` 或 `YYYY-MM-DD`
    pub start_time: Option<String>,
    /// 结束时间，`YYYY-MM-DD HH:MM:SS` 或 `YYYY-MM-DD`
    pub end_time: Option<String>,
    /// 登录结果：success / failed
    pub result: Option<String>,
    /// 登录类型
    pub login_type: Option<String>,
}

impl From<ListLoginLogsQuery> for LoginLogPageRequest {
    fn from(query: ListLoginLogsQuery) -> Self {
        Self {
            page_details: default_page(query.current, query.size),
            filter: LoginLogFilter {
                keywords: query.keywords,
                start_time: query.start_time,
                end_time: query.end_time,
                result: query.result,
                login_type: query.login_type,
            },
        }
    }
}

/// 登录日志导出查询
#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportLoginLogsQuery {
    /// 关键词：账号 / 域 / IP / 地址 / User-Agent
    pub keywords: Option<String>,
    /// 开始时间，`YYYY-MM-DD HH:MM:SS` 或 `YYYY-MM-DD`
    pub start_time: Option<String>,
    /// 结束时间，`YYYY-MM-DD HH:MM:SS` 或 `YYYY-MM-DD`
    pub end_time: Option<String>,
    /// 登录结果：success / failed
    pub result: Option<String>,
    /// 登录类型
    pub login_type: Option<String>,
    /// 最大导出行数，默认 10000
    pub limit: Option<u64>,
}

impl From<ExportLoginLogsQuery> for LoginLogExportRequest {
    fn from(query: ExportLoginLogsQuery) -> Self {
        Self {
            filter: LoginLogFilter {
                keywords: query.keywords,
                start_time: query.start_time,
                end_time: query.end_time,
                result: query.result,
                login_type: query.login_type,
            },
            limit: query.limit,
        }
    }
}

// ==================== 响应定义 ====================

/// 登录日志行响应
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SysLoginLogResponse {
    /// 日志ID
    pub id: i32,
    /// 用户ID
    pub user_id: String,
    /// 用户名
    pub username: String,
    /// 所属域
    pub domain: String,
    /// 登录时间（毫秒时间戳）
    pub login_time: u64,
    /// 客户端 IP
    pub ip: String,
    /// 客户端端口
    pub port: Option<i32>,
    /// IP 归属地
    pub address: String,
    /// User-Agent
    pub user_agent: String,
    /// 请求 ID
    pub request_id: String,
    /// 登录类型
    pub r#type: String,
    /// 创建时间（毫秒时间戳）
    pub created_at: u64,
    /// 创建人
    pub created_by: String,
    /// 登录结果
    pub result: String,
    /// 失败原因
    pub fail_reason: Option<String>,
}

impl From<server_service::admin::SysLoginLogModel> for SysLoginLogResponse {
    fn from(model: server_service::admin::SysLoginLogModel) -> Self {
        Self {
            id: model.id,
            user_id: model.user_id,
            username: model.username,
            domain: model.domain,
            login_time: model.login_time,
            ip: model.ip,
            port: model.port,
            address: model.address,
            user_agent: model.user_agent,
            request_id: model.request_id,
            r#type: model.r#type,
            created_at: model.created_at,
            created_by: model.created_by,
            result: model.result,
            fail_reason: model.fail_reason,
        }
    }
}

pub struct SysLoginLogApi;

impl SysLoginLogApi {
    /// 登录日志分页列表
    pub async fn get_paginated_login_logs(
        Query(query): Query<ListLoginLogsQuery>,
        Extension(service): Extension<Arc<SysLoginLogService>>,
    ) -> Result<Res<PaginatedData<SysLoginLogResponse>>, AppError> {
        let data = service.find_paginated_login_logs(query.into()).await?;

        Ok(Res::new_data(PaginatedData {
            current: data.current,
            size: data.size,
            total: data.total,
            records: data.records.into_iter().map(Into::into).collect(),
        }))
    }

    /// 按当前筛选条件导出登录日志 CSV
    pub async fn export_login_logs(
        Query(query): Query<ExportLoginLogsQuery>,
        Extension(service): Extension<Arc<SysLoginLogService>>,
    ) -> Result<Response, AppError> {
        let csv = service.export_login_logs(query.into()).await?;

        Ok(csv_response("login-logs.csv", csv))
    }
}

fn default_page(current: Option<u64>, size: Option<u64>) -> PageRequest {
    PageRequest {
        current: current.unwrap_or(1),
        size: size.unwrap_or(10),
    }
}

/// 构造 CSV 下载响应
pub(crate) fn csv_response(filename: &str, csv: String) -> Response {
    let headers = [
        ("content-type", "text/csv; charset=utf-8".to_string()),
        (
            "content-disposition",
            format!("attachment; filename=\"{filename}\""),
        ),
    ];

    (headers, csv).into_response()
}
