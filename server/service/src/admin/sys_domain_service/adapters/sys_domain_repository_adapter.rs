//! 系统域仓库适配器
//! 使用 SeaORM 实现系统域的数据库操作

use async_trait::async_trait;
use sea_orm::{ColumnTrait, Condition, EntityTrait, PaginatorTrait, QueryFilter};
use server_core::web::page::PaginatedData;
use server_model::entities::{
    prelude::SysDomain,
    sys_domain::{Column as SysDomainColumn, Model as SysDomainModel},
};

use crate::admin::sys_domain_service::input::DomainPageRequest;
use crate::{
    admin::sys_domain_service::{errors::DomainError, ports::SysDomainRepositoryPort},
    db_helper,
};

/// 系统域仓库适配器
#[derive(Clone)]
pub struct SysDomainRepositoryAdapter;

impl SysDomainRepositoryAdapter {
    /// 创建新的系统域仓库适配器
    pub fn new() -> Self {
        Self
    }
}

impl Default for SysDomainRepositoryAdapter {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl SysDomainRepositoryPort for SysDomainRepositoryAdapter {
    async fn find_paginated(
        &self,
        params: DomainPageRequest,
    ) -> Result<PaginatedData<SysDomainModel>, DomainError> {
        let db = db_helper::get_admin_db_connection().await?;
        let mut query = SysDomain::find();

        if let Some(ref keywords) = params.keywords {
            query = query.filter(Condition::any().add(SysDomainColumn::Name.contains(keywords)));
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

    async fn find_by_id(&self, id: i32) -> Result<Option<SysDomainModel>, DomainError> {
        let db = db_helper::get_admin_db_connection().await?;
        Ok(SysDomain::find_by_id(id).one(db).await?)
    }
}
