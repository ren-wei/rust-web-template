//! 系统组织仓库适配器
//! 使用 SeaORM 实现系统组织的数据库操作

use async_trait::async_trait;
use sea_orm::{ColumnTrait, Condition, EntityTrait, PaginatorTrait, QueryFilter};
use server_core::web::page::PaginatedData;
use server_model::entities::{
    prelude::SysOrganization,
    sys_organization::{Column as SysOrganizationColumn, Model as SysOrganizationModel},
};

use crate::admin::sys_organization_service::input::OrganizationPageRequest;
use crate::{
    admin::sys_organization_service::{
        errors::OrganizationError, ports::SysOrganizationRepositoryPort,
    },
    db_helper,
};

/// 系统组织仓库适配器
#[derive(Clone)]
pub struct SysOrganizationRepositoryAdapter;

impl SysOrganizationRepositoryAdapter {
    /// 创建新的系统组织仓库适配器
    pub fn new() -> Self {
        Self
    }
}

impl Default for SysOrganizationRepositoryAdapter {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl SysOrganizationRepositoryPort for SysOrganizationRepositoryAdapter {
    async fn find_paginated(
        &self,
        params: OrganizationPageRequest,
    ) -> Result<PaginatedData<SysOrganizationModel>, OrganizationError> {
        let db = db_helper::get_admin_db_connection().await?;
        let mut query = SysOrganization::find();

        if let Some(ref keywords) = params.keywords {
            let condition = Condition::any()
                .add(SysOrganizationColumn::Code.contains(keywords))
                .add(SysOrganizationColumn::Name.contains(keywords))
                .add(SysOrganizationColumn::Description.contains(keywords));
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
