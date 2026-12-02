//! 系统端点仓库适配器
//! 使用 SeaORM 实现系统端点的数据库操作

use async_trait::async_trait;
use chrono::Local;
use sea_orm::{
    ColumnTrait, Condition, EntityTrait, IntoActiveModel, PaginatorTrait, QueryFilter, Set,
};
use server_core::web::page::PaginatedData;
use server_model::entities::{
    prelude::SysEndpoint,
    sys_endpoint::{
        ActiveModel as SysEndpointActiveModel, Column as SysEndpointColumn,
        Model as SysEndpointModel,
    },
};

use crate::admin::sys_endpoint_service::input::EndpointPageRequest;
use crate::{
    admin::sys_endpoint_service::{errors::EndpointError, ports::SysEndpointRepositoryPort},
    db_helper,
};

/// 系统端点仓库适配器
#[derive(Clone)]
pub struct SysEndpointRepositoryAdapter;

impl SysEndpointRepositoryAdapter {
    /// 创建新的系统端点仓库适配器
    pub fn new() -> Self {
        Self
    }
}

impl Default for SysEndpointRepositoryAdapter {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl SysEndpointRepositoryPort for SysEndpointRepositoryAdapter {
    async fn find_all(&self) -> Result<Vec<SysEndpointModel>, EndpointError> {
        let db = db_helper::get_admin_db_connection().await?;
        Ok(SysEndpoint::find().all(db).await?)
    }

    async fn upsert_many(&self, endpoints: Vec<SysEndpointModel>) -> Result<(), EndpointError> {
        let db = db_helper::get_admin_db_connection().await?;
        let now = Local::now().naive_local();
        let active_models: Vec<SysEndpointActiveModel> = endpoints
            .into_iter()
            .map(|endpoint| {
                let mut active_model: SysEndpointActiveModel = endpoint.into_active_model();
                active_model.updated_at = Set(Some(now));
                active_model
            })
            .collect();

        SysEndpoint::insert_many(active_models)
            .on_conflict(
                sea_orm::sea_query::OnConflict::column(SysEndpointColumn::Id)
                    .update_columns([
                        SysEndpointColumn::Path,
                        SysEndpointColumn::Method,
                        SysEndpointColumn::Action,
                        SysEndpointColumn::Resource,
                        SysEndpointColumn::Controller,
                        SysEndpointColumn::Summary,
                        SysEndpointColumn::UpdatedAt,
                    ])
                    .to_owned(),
            )
            .exec(db)
            .await?;

        Ok(())
    }

    async fn remove_by_ids(&self, ids: Vec<String>) -> Result<(), EndpointError> {
        let db = db_helper::get_admin_db_connection().await?;
        SysEndpoint::delete_many()
            .filter(SysEndpointColumn::Id.is_in(ids))
            .exec(db)
            .await?;
        Ok(())
    }

    async fn find_paginated(
        &self,
        params: EndpointPageRequest,
    ) -> Result<PaginatedData<SysEndpointModel>, EndpointError> {
        let db = db_helper::get_admin_db_connection().await?;
        let mut query = SysEndpoint::find();

        if let Some(ref keywords) = params.keywords {
            let condition = Condition::any()
                .add(SysEndpointColumn::Path.contains(keywords))
                .add(SysEndpointColumn::Method.contains(keywords))
                .add(SysEndpointColumn::Controller.contains(keywords));
            query = query.filter(condition);
        }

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
}
