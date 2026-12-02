//! 管理后台概览看板服务。

mod adapters;
mod errors;
pub mod input;
pub mod output;
mod ports;
mod service;

pub use errors::DashboardError;
pub use input::DashboardStatsRequest;
pub use output::{
    DashboardCumulativeKpiOutput, DashboardCurrentKpiOutput, DashboardHealthOutput,
    DashboardKpiOutput, DashboardRealtimeOutput, DashboardStatsOutput, DashboardTrendOutput,
};
pub use ports::{
    DashboardCachePort, DashboardHealthServiceType, DashboardHealthStatus, DashboardRealtimeStatus,
    DashboardRepositoryPort, DashboardStatsData,
};
pub use service::{DashboardService, TDashboardService};

pub fn create_default_dashboard_service() -> DashboardService {
    service::DashboardService::new(
        Box::new(adapters::DashboardRepositoryAdapter::new()),
        Box::new(adapters::RedisDashboardCacheAdapter::new()),
    )
}
