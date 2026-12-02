//! 操作日志仓库适配器
//! 使用 SeaORM 实现操作日志的数据库操作

use async_trait::async_trait;
use sea_orm::{
    ActiveModelTrait, ColumnTrait, Condition, EntityTrait, PaginatorTrait, QueryFilter, QueryOrder,
    QuerySelect, Select, Set,
};
use server_core::web::page::PaginatedData;
use server_global::global::OperationLogContext;
use server_model::entities::{
    prelude::SysOperationLog,
    sys_operation_log::{
        ActiveModel as SysOperationLogActiveModel, Column as SysOperationLogColumn,
        Model as SysOperationLogModel,
    },
};

use crate::admin::helper::datetime_helper::parse_query_datetime;
use crate::admin::sys_operation_log_service::input::{
    OperationLogExportRequest, OperationLogFilter, OperationLogPageRequest,
};
use crate::{
    admin::sys_operation_log_service::{
        errors::OperationLogError, ports::SysOperationLogRepositoryPort,
    },
    db_helper,
};

/// 导出默认行数上限
const DEFAULT_EXPORT_LIMIT: u64 = 10_000;

/// 导出最大行数上限
const MAX_EXPORT_LIMIT: u64 = 50_000;

/// 操作日志仓库适配器
#[derive(Clone)]
pub struct SysOperationLogRepositoryAdapter;

impl SysOperationLogRepositoryAdapter {
    /// 创建新的操作日志仓库适配器
    pub fn new() -> Self {
        Self
    }
}

impl Default for SysOperationLogRepositoryAdapter {
    fn default() -> Self {
        Self::new()
    }
}

/// 按筛选条件构造操作日志查询
fn build_query(filter: &OperationLogFilter) -> Select<SysOperationLog> {
    let mut query = SysOperationLog::find();

    if let Some(keywords) = filter.keywords.as_deref().filter(|k| !k.trim().is_empty()) {
        let condition = Condition::any()
            .add(SysOperationLogColumn::Domain.contains(keywords))
            .add(SysOperationLogColumn::Username.contains(keywords))
            .add(SysOperationLogColumn::Ip.contains(keywords))
            .add(SysOperationLogColumn::UserAgent.contains(keywords))
            .add(SysOperationLogColumn::ModuleName.contains(keywords))
            .add(SysOperationLogColumn::Description.contains(keywords))
            .add(SysOperationLogColumn::Url.contains(keywords));
        query = query.filter(condition);
    }

    if let Some(start) = filter
        .start_time
        .as_deref()
        .and_then(|value| parse_query_datetime(value, false))
    {
        query = query.filter(SysOperationLogColumn::CreatedAt.gte(start));
    }

    if let Some(end) = filter
        .end_time
        .as_deref()
        .and_then(|value| parse_query_datetime(value, true))
    {
        query = query.filter(SysOperationLogColumn::CreatedAt.lte(end));
    }

    if let Some(username) = filter
        .username
        .as_deref()
        .filter(|value| !value.trim().is_empty())
    {
        query = query.filter(SysOperationLogColumn::Username.contains(username));
    }

    if let Some(method) = filter
        .method
        .as_deref()
        .filter(|value| !value.trim().is_empty())
    {
        query = query.filter(SysOperationLogColumn::Method.eq(method.to_uppercase()));
    }

    query
}

#[async_trait]
impl SysOperationLogRepositoryPort for SysOperationLogRepositoryAdapter {
    async fn find_paginated(
        &self,
        params: OperationLogPageRequest,
    ) -> Result<PaginatedData<SysOperationLogModel>, OperationLogError> {
        let db = db_helper::get_admin_db_connection().await?;
        let mut query = build_query(&params.filter);

        query = query.order_by_desc(SysOperationLogColumn::CreatedAt);

        let total = query.clone().count(db).await?;
        let records = query
            .paginate(db, params.page_details.size)
            .fetch_page(params.page_details.current - 1)
            .await?;

        Ok(PaginatedData {
            current: params.page_details.current,
            size: params.page_details.size,
            total,
            records,
        })
    }

    async fn find_for_export(
        &self,
        params: OperationLogExportRequest,
    ) -> Result<Vec<SysOperationLogModel>, OperationLogError> {
        let db = db_helper::get_admin_db_connection().await?;
        let limit = params
            .limit
            .unwrap_or(DEFAULT_EXPORT_LIMIT)
            .clamp(1, MAX_EXPORT_LIMIT);

        Ok(build_query(&params.filter)
            .order_by_desc(SysOperationLogColumn::CreatedAt)
            .limit(limit)
            .all(db)
            .await?)
    }

    async fn insert(&self, event: &OperationLogContext) -> Result<(), OperationLogError> {
        let db = db_helper::get_admin_db_connection().await?;

        SysOperationLogActiveModel {
            user_id: Set(event.user_id.clone().unwrap_or_default()),
            username: Set(event.username.clone().unwrap_or_default()),
            domain: Set(event.domain.clone().unwrap_or_default()),
            module_name: Set(event.module_name.clone()),
            description: Set(event.description.clone()),
            request_id: Set(event.request_id.clone()),
            method: Set(event.method.clone()),
            url: Set(event.url.clone()),
            ip: Set(event.ip.clone()),
            user_agent: Set(event.user_agent.clone()),
            params: Set(event.params.clone()),
            body: Set(event.body.clone()),
            response: Set(event.response.clone()),
            start_time: Set(event.start_time),
            end_time: Set(event.end_time),
            duration: Set(event.duration),
            created_at: Set(event.created_at),
            ..Default::default()
        }
        .insert(db)
        .await?;

        Ok(())
    }
}
