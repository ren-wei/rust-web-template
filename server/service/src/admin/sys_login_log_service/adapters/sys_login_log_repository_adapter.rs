//! 登录日志仓库适配器
//! 使用 SeaORM 实现登录日志的数据库操作

use async_trait::async_trait;
use sea_orm::{
    ColumnTrait, Condition, EntityTrait, PaginatorTrait, QueryFilter, QueryOrder, QuerySelect,
    Select,
};
use server_core::web::page::PaginatedData;
use server_model::entities::{
    prelude::SysLoginLog,
    sys_login_log::{Column as SysLoginLogColumn, Model as SysLoginLogModel},
};

use crate::admin::helper::datetime_helper::parse_query_datetime;
use crate::admin::sys_login_log_service::input::{
    LoginLogExportRequest, LoginLogFilter, LoginLogPageRequest,
};
use crate::{
    admin::sys_login_log_service::{errors::LoginLogError, ports::SysLoginLogRepositoryPort},
    db_helper,
};

/// 导出默认行数上限
const DEFAULT_EXPORT_LIMIT: u64 = 10_000;

/// 导出最大行数上限
const MAX_EXPORT_LIMIT: u64 = 50_000;

/// 登录日志仓库适配器
#[derive(Clone)]
pub struct SysLoginLogRepositoryAdapter;

impl SysLoginLogRepositoryAdapter {
    /// 创建新的登录日志仓库适配器
    pub fn new() -> Self {
        Self
    }
}

impl Default for SysLoginLogRepositoryAdapter {
    fn default() -> Self {
        Self::new()
    }
}

/// 按筛选条件构造登录日志查询
fn build_query(filter: &LoginLogFilter) -> Select<SysLoginLog> {
    let mut query = SysLoginLog::find();

    if let Some(keywords) = filter.keywords.as_deref().filter(|k| !k.trim().is_empty()) {
        let condition = Condition::any()
            .add(SysLoginLogColumn::Domain.contains(keywords))
            .add(SysLoginLogColumn::Username.contains(keywords))
            .add(SysLoginLogColumn::Ip.contains(keywords))
            .add(SysLoginLogColumn::Address.contains(keywords))
            .add(SysLoginLogColumn::UserAgent.contains(keywords));
        query = query.filter(condition);
    }

    if let Some(start) = filter
        .start_time
        .as_deref()
        .and_then(|value| parse_query_datetime(value, false))
    {
        query = query.filter(SysLoginLogColumn::LoginTime.gte(start));
    }

    if let Some(end) = filter
        .end_time
        .as_deref()
        .and_then(|value| parse_query_datetime(value, true))
    {
        query = query.filter(SysLoginLogColumn::LoginTime.lte(end));
    }

    if let Some(result) = filter.result.as_deref().filter(|v| !v.trim().is_empty()) {
        query = query.filter(SysLoginLogColumn::Result.eq(result));
    }

    if let Some(login_type) = filter
        .login_type
        .as_deref()
        .filter(|v| !v.trim().is_empty())
    {
        query = query.filter(SysLoginLogColumn::Type.eq(login_type));
    }

    query
}

#[async_trait]
impl SysLoginLogRepositoryPort for SysLoginLogRepositoryAdapter {
    async fn find_paginated(
        &self,
        params: LoginLogPageRequest,
    ) -> Result<PaginatedData<SysLoginLogModel>, LoginLogError> {
        let db = db_helper::get_admin_db_connection().await?;
        let mut query = build_query(&params.filter);

        query = query.order_by_desc(SysLoginLogColumn::LoginTime);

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
        params: LoginLogExportRequest,
    ) -> Result<Vec<SysLoginLogModel>, LoginLogError> {
        let db = db_helper::get_admin_db_connection().await?;
        let limit = params
            .limit
            .unwrap_or(DEFAULT_EXPORT_LIMIT)
            .clamp(1, MAX_EXPORT_LIMIT);

        Ok(build_query(&params.filter)
            .order_by_desc(SysLoginLogColumn::LoginTime)
            .limit(limit)
            .all(db)
            .await?)
    }
}
