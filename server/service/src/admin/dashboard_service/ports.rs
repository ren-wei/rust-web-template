//! 系统概览数据服务端口。

use async_trait::async_trait;
use chrono::NaiveDate;
use serde::{Deserialize, Serialize};

use super::errors::DashboardError;

/// 看板健康检查的服务类型。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum DashboardHealthServiceType {
    Database,
    Redis,
    ObjectStorage,
    Scheduler,
}

/// 单个依赖服务的健康状态。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum DashboardHealthStatus {
    Healthy,
    Unhealthy,
    Unknown,
}

/// 看板整体实时状态。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum DashboardRealtimeStatus {
    Healthy,
    Degraded,
}

/// 仓库层聚合结果；新增业务指标时在这里加字段，再在 `service.rs` 映射到输出。
#[derive(Debug, Clone)]
pub struct DashboardStatsData {
    /// 当前未注销的注册用户数。
    pub current_user_count: u64,
    /// 今日新增注册用户数。
    pub user_created_today: u64,
    /// 本月新增注册用户数。
    pub user_created_this_month: u64,
    /// 历史累计注册用户数（含已注销）。
    pub total_user_count: u64,
    /// 后台账号数。
    pub admin_user_count: u64,
    /// 今日登录次数。
    pub logins_today: u64,
    /// 历史累计登录次数。
    pub total_logins: u64,
    /// 今日定时任务失败次数。
    pub task_failures_today: u64,
    pub trend: Vec<DashboardTrendData>,
}

#[derive(Debug, Clone)]
pub struct DashboardTrendData {
    pub date: NaiveDate,
    pub user_count: u64,
    pub users_created: u64,
    pub logins: u64,
}

#[derive(Debug, Clone)]
pub struct DashboardHealthData {
    pub service_type: DashboardHealthServiceType,
    pub status: DashboardHealthStatus,
    pub latency_ms: Option<u64>,
    pub error: Option<String>,
}

#[async_trait]
pub trait DashboardRepositoryPort: Send + Sync {
    async fn load_stats(&self, days: u32) -> Result<DashboardStatsData, DashboardError>;

    async fn check_health(&self) -> Vec<DashboardHealthData>;
}

/// 概览统计缓存端口。
#[async_trait]
pub trait DashboardCachePort: Send + Sync {
    async fn get(&self, key: &str) -> Result<Option<String>, DashboardError>;

    async fn set_ex(&self, key: &str, value: &str, ttl_seconds: u64) -> Result<(), DashboardError>;
}
