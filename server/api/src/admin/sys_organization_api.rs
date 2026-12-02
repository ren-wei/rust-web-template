//! 系统组织 API

use std::sync::Arc;

use axum::extract::{Extension, Query};
use serde::{Deserialize, Serialize};
use server_core::web::{
    error::AppError,
    page::{PageRequest, PaginatedData},
    res::Res,
};
use server_model::entities::sea_orm_active_enums::Status;
use server_service::admin::{
    OrganizationPageRequest, SysOrganizationService, TOrganizationService,
};

use crate::util::local_millis;

/// 组织列表查询
#[derive(Debug, Deserialize)]
pub struct ListOrganizationsQuery {
    /// 当前页码，默认 1
    pub current: Option<u64>,
    /// 每页大小，默认 10
    pub size: Option<u64>,
    /// 搜索关键词
    pub keywords: Option<String>,
}

// ==================== 响应定义 ====================

/// 组织响应
#[derive(Debug, Serialize)]
pub struct SysOrganizationResponse {
    /// 组织ID
    pub id: i32,
    /// 组织编码
    pub code: String,
    /// 组织名称
    pub name: String,
    /// 描述
    pub description: Option<String>,
    /// 父组织ID
    pub pid: String,
    /// 状态
    pub status: Status,
    /// 创建时间（毫秒时间戳）
    pub created_at: u64,
    /// 创建人
    pub created_by: String,
    /// 更新时间（毫秒时间戳）
    pub updated_at: Option<u64>,
    /// 更新人
    pub updated_by: Option<String>,
}

impl From<server_model::entities::sys_organization::Model> for SysOrganizationResponse {
    fn from(model: server_model::entities::sys_organization::Model) -> Self {
        Self {
            id: model.id,
            code: model.code,
            name: model.name,
            description: model.description,
            pid: model.pid,
            status: model.status,
            created_at: local_millis(model.created_at),
            created_by: model.created_by,
            updated_at: model.updated_at.map(local_millis),
            updated_by: model.updated_by,
        }
    }
}

pub struct SysOrganizationApi;

impl SysOrganizationApi {
    /// 组织分页列表
    pub async fn get_paginated_organizations(
        Query(query): Query<ListOrganizationsQuery>,
        Extension(service): Extension<Arc<SysOrganizationService>>,
    ) -> Result<Res<PaginatedData<SysOrganizationResponse>>, AppError> {
        let data = service
            .find_paginated_organizations(OrganizationPageRequest {
                page_details: default_page(query.current, query.size),
                keywords: query.keywords,
            })
            .await?;

        Ok(Res::new_data(PaginatedData {
            current: data.current,
            size: data.size,
            total: data.total,
            records: data.records.into_iter().map(Into::into).collect(),
        }))
    }
}

fn default_page(current: Option<u64>, size: Option<u64>) -> PageRequest {
    PageRequest {
        current: current.unwrap_or(1),
        size: size.unwrap_or(10),
    }
}
