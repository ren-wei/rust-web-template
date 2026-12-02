//! 系统概览服务实现。

use async_trait::async_trait;
use chrono::Utc;
use server_global::project_warn;
use std::sync::Arc;

use super::errors::DashboardError;
use super::input::DashboardStatsRequest;
use super::output::{
    DashboardCumulativeKpiOutput, DashboardCurrentKpiOutput, DashboardHealthOutput,
    DashboardKpiOutput, DashboardRealtimeOutput, DashboardStatsOutput, DashboardTrendOutput,
};
use super::ports::{
    DashboardCachePort, DashboardHealthStatus, DashboardRealtimeStatus, DashboardRepositoryPort,
};

const CACHE_KEY_PREFIX: &str = "admin:dashboard:stats:v0";
const CACHE_TTL_SECONDS: u64 = 60;

#[async_trait]
pub trait TDashboardService: Send + Sync {
    async fn get_stats(
        &self,
        input: DashboardStatsRequest,
    ) -> Result<DashboardStatsOutput, DashboardError>;

    async fn get_realtime(&self) -> DashboardRealtimeOutput;
}

#[derive(Clone)]
pub struct DashboardService {
    repository: Arc<dyn DashboardRepositoryPort>,
    cache: Arc<dyn DashboardCachePort>,
}

impl DashboardService {
    pub fn new(
        repository: Box<dyn DashboardRepositoryPort>,
        cache: Box<dyn DashboardCachePort>,
    ) -> Self {
        Self {
            repository: Arc::from(repository),
            cache: Arc::from(cache),
        }
    }

    fn cache_key(days: u32) -> String {
        format!("{CACHE_KEY_PREFIX}:{days}")
    }

    fn build_output(
        range_days: u32,
        generated_at: u64,
        from_cache: bool,
        data: super::ports::DashboardStatsData,
    ) -> DashboardStatsOutput {
        DashboardStatsOutput {
            generated_at,
            from_cache,
            range_days,
            kpis: DashboardKpiOutput {
                current: DashboardCurrentKpiOutput {
                    user_count: data.current_user_count,
                    user_created_today: data.user_created_today,
                    logins_today: data.logins_today,
                    task_failures_today: data.task_failures_today,
                },
                cumulative: DashboardCumulativeKpiOutput {
                    user_count: data.total_user_count,
                    user_created_this_month: data.user_created_this_month,
                    admin_user_count: data.admin_user_count,
                    total_logins: data.total_logins,
                },
            },
            trend: data
                .trend
                .into_iter()
                .map(|item| DashboardTrendOutput {
                    date: item.date.to_string(),
                    user_count: item.user_count,
                    users_created: item.users_created,
                    logins: item.logins,
                })
                .collect(),
        }
    }
}

#[async_trait]
impl TDashboardService for DashboardService {
    async fn get_stats(
        &self,
        input: DashboardStatsRequest,
    ) -> Result<DashboardStatsOutput, DashboardError> {
        let cache_key = Self::cache_key(input.days);

        if !input.refresh {
            match self.cache.get(&cache_key).await {
                Ok(Some(raw)) => match serde_json::from_str::<DashboardStatsOutput>(&raw) {
                    Ok(mut output) => {
                        output.from_cache = true;
                        return Ok(output);
                    },
                    Err(error) => {
                        project_warn!(
                            "Invalid dashboard cache payload: key={}, error={}",
                            cache_key,
                            error
                        );
                    },
                },
                Ok(None) => {},
                Err(error) => {
                    project_warn!(
                        "Dashboard cache read failed: key={}, error={}",
                        cache_key,
                        error
                    );
                },
            }
        }

        let data = self.repository.load_stats(input.days).await?;
        let output = Self::build_output(
            input.days,
            Utc::now().timestamp_millis() as u64,
            false,
            data,
        );

        match serde_json::to_string(&output) {
            Ok(payload) => {
                if let Err(error) = self
                    .cache
                    .set_ex(&cache_key, &payload, CACHE_TTL_SECONDS)
                    .await
                {
                    project_warn!(
                        "Dashboard cache write failed: key={}, error={}",
                        cache_key,
                        error
                    );
                }
            },
            Err(error) => {
                project_warn!(
                    "Dashboard cache serialization failed: key={}, error={}",
                    cache_key,
                    error
                );
            },
        }

        Ok(output)
    }

    async fn get_realtime(&self) -> DashboardRealtimeOutput {
        let services = self
            .repository
            .check_health()
            .await
            .into_iter()
            .map(|item| DashboardHealthOutput {
                service_type: item.service_type,
                status: item.status,
                latency_ms: item.latency_ms,
                error: item.error,
            })
            .collect::<Vec<_>>();
        let status = if services
            .iter()
            .all(|item| item.status == DashboardHealthStatus::Healthy)
        {
            DashboardRealtimeStatus::Healthy
        } else {
            DashboardRealtimeStatus::Degraded
        };

        DashboardRealtimeOutput {
            checked_at: Utc::now().timestamp_millis() as u64,
            status,
            services,
        }
    }
}
