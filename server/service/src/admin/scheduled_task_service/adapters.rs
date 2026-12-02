//! 定时任务执行记录仓库适配器。

use async_trait::async_trait;
use chrono::NaiveDateTime;
use sea_orm::{
    ActiveModelTrait, ColumnTrait, EntityTrait, PaginatorTrait, QueryFilter, QueryOrder, Set,
};
use serde_json::Value;
use server_core::web::page::PaginatedData;
use server_model::entities::tb_scheduled_task_record;

use super::errors::ScheduledTaskError;
use super::input::ScheduledTaskRecordPageRequest;
use super::ports::ScheduledTaskRepositoryPort;
use crate::db_helper;

#[derive(Clone, Default)]
pub struct ScheduledTaskRepositoryAdapter;

impl ScheduledTaskRepositoryAdapter {
    pub fn new() -> Self {
        Self
    }
}

#[async_trait]
impl ScheduledTaskRepositoryPort for ScheduledTaskRepositoryAdapter {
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
    ) -> Result<(), ScheduledTaskError> {
        let db = db_helper::get_admin_db_connection().await?;
        tb_scheduled_task_record::ActiveModel {
            task_name: Set(task_name.to_string()),
            started_at: Set(started_at),
            completed_at: Set(completed_at),
            duration_ms: Set(duration_ms.max(0)),
            status: Set(status.to_string()),
            error_message: Set(error_message),
            metrics: Set(metrics),
            ..Default::default()
        }
        .insert(db)
        .await?;

        Ok(())
    }

    async fn find_paginated(
        &self,
        params: &ScheduledTaskRecordPageRequest,
    ) -> Result<PaginatedData<tb_scheduled_task_record::Model>, ScheduledTaskError> {
        let db = db_helper::get_admin_db_connection().await?;
        let mut query = tb_scheduled_task_record::Entity::find();

        if let Some(task_name) = params
            .filter
            .task_name
            .as_deref()
            .filter(|value| !value.trim().is_empty())
        {
            query = query.filter(tb_scheduled_task_record::Column::TaskName.contains(task_name));
        }
        if let Some(status) = params
            .filter
            .status
            .as_deref()
            .filter(|value| !value.trim().is_empty())
        {
            query = query.filter(tb_scheduled_task_record::Column::Status.eq(status));
        }

        let total = query.clone().count(db).await?;
        let records = query
            .order_by_desc(tb_scheduled_task_record::Column::StartedAt)
            .order_by_desc(tb_scheduled_task_record::Column::Id)
            .paginate(db, params.page_details.size)
            .fetch_page(params.page_details.current.saturating_sub(1))
            .await?;

        Ok(PaginatedData {
            current: params.page_details.current,
            size: params.page_details.size,
            total,
            records,
        })
    }
}
