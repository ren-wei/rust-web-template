//! 定时任务执行记录服务端口。

use async_trait::async_trait;
use chrono::NaiveDateTime;
use serde_json::Value;
use server_core::web::page::PaginatedData;
use server_model::entities::tb_scheduled_task_record::Model;

use super::errors::ScheduledTaskError;
use super::input::ScheduledTaskRecordPageRequest;

#[cfg_attr(test, mockall::automock)]
#[async_trait]
pub trait ScheduledTaskRepositoryPort: Send + Sync {
    #[allow(clippy::too_many_arguments)]
    async fn insert(
        &self,
        task_name: &str,
        started_at: NaiveDateTime,
        completed_at: NaiveDateTime,
        duration_ms: i64,
        status: &str,
        error_message: Option<String>,
        metrics: Option<Value>,
    ) -> Result<(), ScheduledTaskError>;

    async fn find_paginated(
        &self,
        params: &ScheduledTaskRecordPageRequest,
    ) -> Result<PaginatedData<Model>, ScheduledTaskError>;
}
