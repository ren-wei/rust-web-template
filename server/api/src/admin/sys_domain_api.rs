//! 系统域 API

use std::sync::Arc;

use crate::util::local_millis;
use axum::{
    Extension,
    extract::{Path, Query},
};
use serde::{Deserialize, Serialize};
use server_core::web::{
    auth::User,
    error::AppError,
    page::{PageRequest, PaginatedData},
    res::Res,
    validator::ValidatedForm,
};
use server_model::entities::sea_orm_active_enums::Status;
use server_service::admin::{
    CreateDomainInput, DomainPageRequest, SysDomainService, TDomainService, UpdateDomainInput,
};
use utoipa::{IntoParams, ToSchema};
use validator::Validate;

// ==================== 请求定义 ====================

/// 域列表查询
#[derive(Debug, Deserialize, Validate, IntoParams, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ListDomainsQuery {
    /// 当前页码，默认 1
    pub current: Option<u64>,
    /// 每页大小，默认 10
    pub size: Option<u64>,
    /// 搜索关键词（域名称）
    pub keywords: Option<String>,
}

/// 创建域
#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct CreateDomainRequest {
    /// 域编码
    #[validate(length(
        min = 1,
        max = 50,
        message = "域编码不能为空，且长度不能超过 50 个字符"
    ))]
    pub code: String,
    /// 域名称
    #[validate(length(
        min = 1,
        max = 100,
        message = "域名称不能为空，且长度不能超过 100 个字符"
    ))]
    pub name: String,
    /// 描述
    #[validate(length(max = 500, message = "描述不能超过 500 个字符"))]
    pub description: Option<String>,
}

impl From<CreateDomainRequest> for CreateDomainInput {
    fn from(request: CreateDomainRequest) -> Self {
        Self {
            code: request.code,
            name: request.name,
            description: request.description,
        }
    }
}

/// 更新域
#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct UpdateDomainRequest {
    /// 域ID
    pub id: String,
    #[serde(flatten)]
    #[schema(inline)]
    #[validate(nested)]
    pub domain: CreateDomainRequest,
}

impl From<UpdateDomainRequest> for UpdateDomainInput {
    fn from(request: UpdateDomainRequest) -> Self {
        Self {
            id: request.id,
            domain: request.domain.into(),
        }
    }
}

// ==================== 响应定义 ====================

/// 域响应
#[derive(Debug, Serialize, ToSchema)]
pub struct SysDomainResponse {
    /// 域ID
    pub id: i32,
    /// 域编码
    pub code: String,
    /// 域名称
    pub name: String,
    /// 描述
    pub description: Option<String>,
    /// 状态
    pub status: Status,
    /// 创建时间（毫秒时间戳）
    pub created_at: u64,
    /// 创建人用户ID
    pub created_by: String,
    /// 创建人显示名称；`created_by` 存的是用户 ID，未登记（如系统写入）时为空
    pub created_by_name: Option<String>,
    /// 更新时间（毫秒时间戳）
    pub updated_at: Option<u64>,
    /// 更新人用户ID
    pub updated_by: Option<String>,
}

impl From<server_service::admin::SysDomainOutput> for SysDomainResponse {
    fn from(output: server_service::admin::SysDomainOutput) -> Self {
        Self {
            id: output.id,
            code: output.code,
            name: output.name,
            description: output.description,
            status: output.status,
            created_at: local_millis(output.created_at),
            created_by: output.created_by,
            created_by_name: output.created_by_name,
            updated_at: output.updated_at.map(local_millis),
            updated_by: output.updated_by,
        }
    }
}

/// 域分页响应
#[derive(Debug, Serialize, ToSchema)]
pub struct SysDomainPageResponse {
    pub current: u64,
    pub size: u64,
    pub total: u64,
    pub records: Vec<SysDomainResponse>,
}

impl From<PaginatedData<server_service::admin::SysDomainOutput>> for SysDomainPageResponse {
    fn from(data: PaginatedData<server_service::admin::SysDomainOutput>) -> Self {
        Self {
            current: data.current,
            size: data.size,
            total: data.total,
            records: data.records.into_iter().map(Into::into).collect(),
        }
    }
}

/// 域 API 响应包装
#[derive(Debug, Serialize, ToSchema)]
pub struct SysDomainApiResponse {
    pub data: Option<SysDomainResponse>,
}

/// 域分页 API 响应包装
#[derive(Debug, Serialize, ToSchema)]
pub struct SysDomainPageApiResponse {
    pub data: Option<SysDomainPageResponse>,
}

// ==================== 接口 ====================

#[utoipa::path(
    get,
    path = "/admin/domain",
    params(ListDomainsQuery),
    responses(
        (status = 200, description = "域分页列表", body = SysDomainPageApiResponse)
    ),
    summary = "获取域名列表",
    tag = "admin/domain"
)]
/// 获取域名列表
pub async fn get_paginated_domains(
    Query(query): Query<ListDomainsQuery>,
    Extension(service): Extension<Arc<SysDomainService>>,
) -> Result<Res<SysDomainPageResponse>, AppError> {
    let params = DomainPageRequest {
        page_details: default_page(query.current, query.size),
        keywords: query.keywords,
    };

    service
        .find_paginated_domains(params)
        .await
        .map(|data| Res::new_data(data.into()))
        .map_err(Into::into)
}

#[utoipa::path(
    post,
    path = "/admin/domain",
    request_body = CreateDomainRequest,
    responses(
        (status = 200, description = "创建域名成功", body = SysDomainApiResponse)
    ),
    summary = "创建域名",
    tag = "admin/domain"
)]
/// 创建域名
pub async fn create_domain(
    Extension(service): Extension<Arc<SysDomainService>>,
    Extension(user): Extension<User>,
    ValidatedForm(input): ValidatedForm<CreateDomainRequest>,
) -> Result<Res<SysDomainResponse>, AppError> {
    service
        .create_domain(input.into(), &user.user_id())
        .await
        .map(|output| Res::new_data(output.into()))
        .map_err(Into::into)
}

#[utoipa::path(
    get,
    path = "/admin/domain/{id}",
    params(("id" = String, Path, description = "域ID")),
    responses(
        (status = 200, description = "域详情", body = SysDomainApiResponse)
    ),
    summary = "获取域名详情",
    tag = "admin/domain"
)]
/// 获取域名详情
pub async fn get_domain(
    Path(id): Path<String>,
    Extension(service): Extension<Arc<SysDomainService>>,
) -> Result<Res<SysDomainResponse>, AppError> {
    service
        .get_domain(&id)
        .await
        .map(|output| Res::new_data(output.into()))
        .map_err(Into::into)
}

#[utoipa::path(
    put,
    path = "/admin/domain",
    request_body = UpdateDomainRequest,
    responses(
        (status = 200, description = "更新域名成功", body = SysDomainApiResponse)
    ),
    summary = "更新域名",
    tag = "admin/domain"
)]
/// 更新域名
pub async fn update_domain(
    Extension(service): Extension<Arc<SysDomainService>>,
    ValidatedForm(input): ValidatedForm<UpdateDomainRequest>,
) -> Result<Res<SysDomainResponse>, AppError> {
    service
        .update_domain(input.into())
        .await
        .map(|output| Res::new_data(output.into()))
        .map_err(Into::into)
}

#[utoipa::path(
    delete,
    path = "/admin/domain/{id}",
    params(("id" = String, Path, description = "域ID")),
    responses(
        (status = 200, description = "删除域名成功")
    ),
    summary = "删除域名",
    tag = "admin/domain"
)]
/// 删除域名
pub async fn delete_domain(
    Path(id): Path<String>,
    Extension(service): Extension<Arc<SysDomainService>>,
) -> Result<Res<()>, AppError> {
    service
        .delete_domain(&id)
        .await
        .map(Res::new_data)
        .map_err(Into::into)
}

fn default_page(current: Option<u64>, size: Option<u64>) -> PageRequest {
    PageRequest {
        current: current.unwrap_or(1),
        size: size.unwrap_or(10),
    }
}

pub mod openapi {
    use utoipa::OpenApi;

    use super::*;

    #[derive(OpenApi)]
    #[openapi(
        paths(
            super::get_paginated_domains,
            super::create_domain,
            super::get_domain,
            super::update_domain,
            super::delete_domain,
        ),
        components(
            schemas(
                SysDomainResponse,
                SysDomainPageResponse,
                SysDomainApiResponse,
                SysDomainPageApiResponse,
                ListDomainsQuery,
                CreateDomainRequest,
                UpdateDomainRequest,
            )
        ),
        tags((name = "admin/domain", description = "管理后台 - 域管理"))
    )]
    pub struct DomainOpenApi;

    #[allow(dead_code)]
    pub fn openapi() -> utoipa::openapi::OpenApi {
        DomainOpenApi::openapi()
    }
}
