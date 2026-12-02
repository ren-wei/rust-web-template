//! 系统概览服务输出。

use serde::{Deserialize, Serialize};

use super::ports::{DashboardHealthServiceType, DashboardHealthStatus, DashboardRealtimeStatus};

#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct DashboardStatsOutput {
    pub generated_at: u64,
    pub from_cache: bool,
    pub range_days: u32,
    pub kpis: DashboardKpiOutput,
    pub trend: Vec<DashboardTrendOutput>,
}

#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct DashboardKpiOutput {
    pub current: DashboardCurrentKpiOutput,
    pub cumulative: DashboardCumulativeKpiOutput,
}

#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct DashboardCurrentKpiOutput {
    /// 当前未注销的注册用户数。
    pub user_count: u64,
    /// 今日新增注册用户数。
    pub user_created_today: u64,
    /// 今日登录次数。
    pub logins_today: u64,
    /// 今日定时任务失败次数。
    pub task_failures_today: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct DashboardCumulativeKpiOutput {
    /// 历史累计注册用户数（含已注销）。
    pub user_count: u64,
    /// 本月新增注册用户数。
    pub user_created_this_month: u64,
    /// 后台账号数。
    pub admin_user_count: u64,
    /// 历史累计登录次数。
    pub total_logins: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct DashboardTrendOutput {
    /// 日期，格式为 YYYY-MM-DD（+08:00 业务日期）。
    pub date: String,
    /// 截至当日累计注册用户数。
    pub user_count: u64,
    /// 当日新增注册用户数。
    pub users_created: u64,
    /// 当日登录次数。
    pub logins: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct DashboardRealtimeOutput {
    pub checked_at: u64,
    pub status: DashboardRealtimeStatus,
    pub services: Vec<DashboardHealthOutput>,
}

#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct DashboardHealthOutput {
    #[serde(rename = "type")]
    pub service_type: DashboardHealthServiceType,
    pub status: DashboardHealthStatus,
    pub latency_ms: Option<u64>,
    pub error: Option<String>,
}
