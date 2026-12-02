//! 管理后台概览看板 API。

use std::sync::Arc;

use axum::{Extension, extract::Query};
use serde::{Deserialize, Serialize};
use server_core::web::{error::AppError, res::Res};
use server_service::admin::{
    DashboardHealthServiceType, DashboardHealthStatus, DashboardRealtimeStatus, DashboardService,
    DashboardStatsRequest, TDashboardService,
};
use utoipa::{IntoParams, ToSchema};
use validator::Validate;

// ==================== 请求定义 ====================

/// 概览统计查询
#[derive(Debug, Deserialize, Validate, IntoParams, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct DashboardStatsQuery {
    /// 趋势天数，支持 7 到 30 天，默认 14 天。
    pub days: Option<u32>,
    /// 是否跳过 60 秒 Redis 缓存并强制回源数据库。
    pub refresh: Option<bool>,
}

// ==================== 响应定义 ====================

/// 概览统计响应
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct DashboardStatsResponse {
    /// 生成时刻（毫秒时间戳）
    pub generated_at: u64,
    /// 是否直接返回 Redis 缓存
    pub from_cache: bool,
    /// 统计天数
    pub range_days: u32,
    /// 关键指标
    pub kpis: DashboardKpiResponse,
    /// 用户 / 登录趋势
    pub trend: Vec<DashboardTrendResponse>,
}

/// 关键指标
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct DashboardKpiResponse {
    /// 当前 / 今日指标
    pub current: DashboardCurrentKpiResponse,
    /// 累计 / 本月指标
    pub cumulative: DashboardCumulativeKpiResponse,
}

/// 当前 / 今日指标
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct DashboardCurrentKpiResponse {
    /// 当前未注销的注册用户数
    pub user_count: u64,
    /// 今日新增注册用户数
    pub user_created_today: u64,
    /// 今日登录次数
    pub logins_today: u64,
    /// 今日定时任务失败次数
    pub task_failures_today: u64,
}

/// 累计 / 本月指标
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct DashboardCumulativeKpiResponse {
    /// 历史累计注册用户数（含已注销）
    pub user_count: u64,
    /// 本月新增注册用户数
    pub user_created_this_month: u64,
    /// 后台账号数
    pub admin_user_count: u64,
    /// 历史累计登录次数
    pub total_logins: u64,
}

/// 趋势数据点
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct DashboardTrendResponse {
    /// 日期，格式为 YYYY-MM-DD（+08:00 业务日期）。
    pub date: String,
    /// 截至当日累计用户数
    pub user_count: u64,
    /// 当日新增注册用户数
    pub users_created: u64,
    /// 当日登录次数
    pub logins: u64,
}

/// 系统实时状态响应
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct DashboardRealtimeResponse {
    /// 检查时刻（毫秒时间戳）
    pub checked_at: u64,
    /// 整体状态
    pub status: DashboardRealtimeStatus,
    /// 各依赖服务健康状态
    pub services: Vec<DashboardHealthResponse>,
}

/// 单个依赖服务的健康状态
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct DashboardHealthResponse {
    /// 服务类型
    #[serde(rename = "type")]
    pub service_type: DashboardHealthServiceType,
    /// 健康状态
    pub status: DashboardHealthStatus,
    /// 响应延迟（毫秒）
    pub latency_ms: Option<u64>,
    /// 失败原因
    pub error: Option<String>,
}

/// 具名外壳：泛型 `Res<T>` 的 data 字段需要具名 schema 才能被文档生成器展开。
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct DashboardStatsApiResponse {
    pub data: Option<DashboardStatsResponse>,
}

/// 具名外壳：泛型 `Res<T>` 的 data 字段需要具名 schema 才能被文档生成器展开。
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct DashboardRealtimeApiResponse {
    pub data: Option<DashboardRealtimeResponse>,
}

// ==================== From trait 实现 ====================

impl From<server_service::admin::DashboardStatsOutput> for DashboardStatsResponse {
    fn from(output: server_service::admin::DashboardStatsOutput) -> Self {
        Self {
            generated_at: output.generated_at,
            from_cache: output.from_cache,
            range_days: output.range_days,
            kpis: output.kpis.into(),
            trend: output.trend.into_iter().map(Into::into).collect(),
        }
    }
}

impl From<server_service::admin::DashboardKpiOutput> for DashboardKpiResponse {
    fn from(output: server_service::admin::DashboardKpiOutput) -> Self {
        Self {
            current: output.current.into(),
            cumulative: output.cumulative.into(),
        }
    }
}

impl From<server_service::admin::DashboardCurrentKpiOutput> for DashboardCurrentKpiResponse {
    fn from(output: server_service::admin::DashboardCurrentKpiOutput) -> Self {
        Self {
            user_count: output.user_count,
            user_created_today: output.user_created_today,
            logins_today: output.logins_today,
            task_failures_today: output.task_failures_today,
        }
    }
}

impl From<server_service::admin::DashboardCumulativeKpiOutput> for DashboardCumulativeKpiResponse {
    fn from(output: server_service::admin::DashboardCumulativeKpiOutput) -> Self {
        Self {
            user_count: output.user_count,
            user_created_this_month: output.user_created_this_month,
            admin_user_count: output.admin_user_count,
            total_logins: output.total_logins,
        }
    }
}

impl From<server_service::admin::DashboardTrendOutput> for DashboardTrendResponse {
    fn from(output: server_service::admin::DashboardTrendOutput) -> Self {
        Self {
            date: output.date,
            user_count: output.user_count,
            users_created: output.users_created,
            logins: output.logins,
        }
    }
}

impl From<server_service::admin::DashboardRealtimeOutput> for DashboardRealtimeResponse {
    fn from(output: server_service::admin::DashboardRealtimeOutput) -> Self {
        Self {
            checked_at: output.checked_at,
            status: output.status,
            services: output.services.into_iter().map(Into::into).collect(),
        }
    }
}

impl From<server_service::admin::DashboardHealthOutput> for DashboardHealthResponse {
    fn from(output: server_service::admin::DashboardHealthOutput) -> Self {
        Self {
            service_type: output.service_type,
            status: output.status,
            latency_ms: output.latency_ms,
            error: output.error,
        }
    }
}

// ==================== API 实现 ====================

#[utoipa::path(
    get,
    path = "/admin/dashboard/stats",
    params(DashboardStatsQuery),
    responses(
        (status = 200, description = "系统概览统计", body = DashboardStatsApiResponse)
    ),
    summary = "获取系统概览统计",
    tag = "admin/dashboard"
)]
/// 获取系统概览统计。
pub async fn get_dashboard_stats(
    Query(query): Query<DashboardStatsQuery>,
    Extension(service): Extension<Arc<DashboardService>>,
) -> Result<Res<DashboardStatsResponse>, AppError> {
    let days = query.days.unwrap_or(14).clamp(7, 30);
    let stats = service
        .get_stats(DashboardStatsRequest {
            days,
            refresh: query.refresh.unwrap_or(false),
        })
        .await?;
    Ok(Res::new_data(stats.into()))
}

#[utoipa::path(
    get,
    path = "/admin/dashboard/realtime",
    responses(
        (status = 200, description = "系统实时健康状态", body = DashboardRealtimeApiResponse)
    ),
    summary = "获取系统实时健康状态",
    tag = "admin/dashboard"
)]
/// 获取系统实时健康状态。
pub async fn get_dashboard_realtime(
    Extension(service): Extension<Arc<DashboardService>>,
) -> Result<Res<DashboardRealtimeResponse>, AppError> {
    let realtime = service.get_realtime().await;
    Ok(Res::new_data(realtime.into()))
}

pub mod openapi {
    use utoipa::OpenApi;

    use super::*;

    #[derive(OpenApi)]
    #[openapi(
        paths(super::get_dashboard_stats, super::get_dashboard_realtime),
        components(
            schemas(
                DashboardStatsQuery,
                DashboardStatsResponse,
                DashboardKpiResponse,
                DashboardCurrentKpiResponse,
                DashboardCumulativeKpiResponse,
                DashboardTrendResponse,
                DashboardRealtimeResponse,
                DashboardHealthResponse,
                DashboardStatsApiResponse,
                DashboardRealtimeApiResponse
            )
        ),
        tags((name = "admin/dashboard", description = "管理后台 - 系统概览"))
    )]
    pub struct DashboardOpenApi;

    #[allow(dead_code)]
    pub fn openapi() -> utoipa::openapi::OpenApi {
        DashboardOpenApi::openapi()
    }
}
