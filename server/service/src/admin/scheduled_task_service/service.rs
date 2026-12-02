//! 定时任务执行记录服务实现。

use async_trait::async_trait;
use chrono::NaiveDateTime;
use serde_json::Value;
use server_core::web::page::PaginatedData;
use std::sync::Arc;
use tracing::instrument;

use super::errors::ScheduledTaskError;
use super::input::ScheduledTaskRecordPageRequest;
use super::output::ScheduledTaskRecordOutput;
use super::ports::ScheduledTaskRepositoryPort;

#[async_trait]
pub trait TScheduledTaskRecordService: Send + Sync {
    #[allow(clippy::too_many_arguments)]
    async fn record_execution(
        &self,
        task_name: &str,
        started_at: NaiveDateTime,
        completed_at: NaiveDateTime,
        duration_ms: i64,
        status: &str,
        error_message: Option<String>,
        metrics: Option<Value>,
    ) -> Result<(), ScheduledTaskError>;

    async fn list_records(
        &self,
        params: ScheduledTaskRecordPageRequest,
    ) -> Result<PaginatedData<ScheduledTaskRecordOutput>, ScheduledTaskError>;
}

#[derive(Clone)]
pub struct ScheduledTaskRecordService {
    repo: Arc<dyn ScheduledTaskRepositoryPort>,
}

impl ScheduledTaskRecordService {
    pub fn new(repo: Box<dyn ScheduledTaskRepositoryPort>) -> Self {
        Self {
            repo: Arc::from(repo),
        }
    }
}

#[async_trait]
impl TScheduledTaskRecordService for ScheduledTaskRecordService {
    #[instrument(skip_all)]
    #[allow(clippy::too_many_arguments)]
    async fn record_execution(
        &self,
        task_name: &str,
        started_at: NaiveDateTime,
        completed_at: NaiveDateTime,
        duration_ms: i64,
        status: &str,
        error_message: Option<String>,
        metrics: Option<Value>,
    ) -> Result<(), ScheduledTaskError> {
        self.repo
            .insert(
                task_name,
                started_at,
                completed_at,
                duration_ms,
                status,
                error_message,
                metrics,
            )
            .await
    }

    #[instrument(skip_all)]
    async fn list_records(
        &self,
        params: ScheduledTaskRecordPageRequest,
    ) -> Result<PaginatedData<ScheduledTaskRecordOutput>, ScheduledTaskError> {
        let page = self.repo.find_paginated(&params).await?;
        Ok(PaginatedData {
            current: page.current,
            size: page.size,
            total: page.total,
            records: page
                .records
                .into_iter()
                .map(ScheduledTaskRecordOutput::from)
                .collect(),
        })
    }
}
