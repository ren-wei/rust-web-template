//! 系统访问密钥 API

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
    AccessKeyPageRequest, CreateAccessKeyInput, SysAccessKeyService, TAccessKeyService,
};
use utoipa::{IntoParams, ToSchema};
use validator::Validate;

// ==================== 请求定义 ====================

/// 访问密钥列表查询
#[derive(Debug, Deserialize, Validate, IntoParams, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ListAccessKeysQuery {
    /// 当前页码，默认 1
    pub current: Option<u64>,
    /// 每页大小，默认 10
    pub size: Option<u64>,
    /// 搜索关键词
    pub keywords: Option<String>,
}

/// 创建访问密钥
#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct CreateAccessKeyRequest {
    /// 所属域
    pub domain: String,
    /// 状态
    pub status: Status,
    /// 描述
    #[validate(length(max = 200, message = "描述不能超过 200 个字符"))]
    pub description: Option<String>,
}

impl From<CreateAccessKeyRequest> for CreateAccessKeyInput {
    fn from(request: CreateAccessKeyRequest) -> Self {
        Self {
            domain: request.domain,
            status: request.status,
            description: request.description,
        }
    }
}

// ==================== 响应定义 ====================

/// 访问密钥响应
#[derive(Debug, Serialize, ToSchema)]
pub struct SysAccessKeyResponse {
    /// 访问密钥ID
    pub id: i32,
    /// 所属域
    pub domain: String,
    /// 访问密钥 Key
    pub access_key_id: String,
    /// 访问密钥 Secret
    pub access_key_secret: String,
    /// 状态
    pub status: Status,
    /// 描述
    pub description: Option<String>,
    /// 创建时间（毫秒时间戳）
    pub created_at: u64,
    /// 创建人用户ID
    pub created_by: String,
    /// 创建人显示名称；`created_by` 存的是用户 ID，未登记（如系统写入）时为空
    pub created_by_name: Option<String>,
}

impl From<server_service::admin::SysAccessKeyOutput> for SysAccessKeyResponse {
    fn from(output: server_service::admin::SysAccessKeyOutput) -> Self {
        Self {
            id: output.id,
            domain: output.domain,
            access_key_id: output.access_key_id,
            access_key_secret: output.access_key_secret,
            status: output.status,
            description: output.description,
            created_at: local_millis(output.created_at),
            created_by: output.created_by,
            created_by_name: output.created_by_name,
        }
    }
}

/// 访问密钥分页响应
#[derive(Debug, Serialize, ToSchema)]
pub struct SysAccessKeyPageResponse {
    pub current: u64,
    pub size: u64,
    pub total: u64,
    pub records: Vec<SysAccessKeyResponse>,
}

impl From<PaginatedData<server_service::admin::SysAccessKeyOutput>> for SysAccessKeyPageResponse {
    fn from(data: PaginatedData<server_service::admin::SysAccessKeyOutput>) -> Self {
        Self {
            current: data.current,
            size: data.size,
            total: data.total,
            records: data.records.into_iter().map(Into::into).collect(),
        }
    }
}

/// 访问密钥 API 响应包装
#[derive(Debug, Serialize, ToSchema)]
pub struct SysAccessKeyApiResponse {
    pub data: Option<SysAccessKeyResponse>,
}

/// 访问密钥分页 API 响应包装
#[derive(Debug, Serialize, ToSchema)]
pub struct SysAccessKeyPageApiResponse {
    pub data: Option<SysAccessKeyPageResponse>,
}

// ==================== 接口 ====================

#[utoipa::path(
    get,
    path = "/admin/access-key",
    params(ListAccessKeysQuery),
    responses(
        (status = 200, description = "访问密钥分页列表", body = SysAccessKeyPageApiResponse)
    ),
    summary = "获取访问密钥列表",
    tag = "admin/access-key"
)]
/// 获取访问密钥列表
pub async fn get_paginated_access_keys(
    Query(query): Query<ListAccessKeysQuery>,
    Extension(service): Extension<Arc<SysAccessKeyService>>,
) -> Result<Res<SysAccessKeyPageResponse>, AppError> {
    let params = AccessKeyPageRequest {
        page_details: default_page(query.current, query.size),
        keywords: query.keywords,
    };

    service
        .find_paginated_access_keys(params)
        .await
        .map(|data| Res::new_data(data.into()))
        .map_err(Into::into)
}

#[utoipa::path(
    post,
    path = "/admin/access-key",
    request_body = CreateAccessKeyRequest,
    responses(
        (status = 200, description = "创建访问密钥成功", body = SysAccessKeyApiResponse)
    ),
    summary = "创建访问密钥",
    tag = "admin/access-key"
)]
/// 创建访问密钥
pub async fn create_access_key(
    Extension(service): Extension<Arc<SysAccessKeyService>>,
    Extension(user): Extension<User>,
    ValidatedForm(input): ValidatedForm<CreateAccessKeyRequest>,
) -> Result<Res<SysAccessKeyResponse>, AppError> {
    service
        .create_access_key(input.into(), &user.user_id())
        .await
        .map(|output| Res::new_data(output.into()))
        .map_err(Into::into)
}

#[utoipa::path(
    delete,
    path = "/admin/access-key/{id}",
    params(("id" = String, Path, description = "访问密钥ID")),
    responses(
        (status = 200, description = "删除访问密钥成功")
    ),
    summary = "删除访问密钥",
    tag = "admin/access-key"
)]
/// 删除访问密钥
pub async fn delete_access_key(
    Path(id): Path<String>,
    Extension(service): Extension<Arc<SysAccessKeyService>>,
) -> Result<Res<()>, AppError> {
    service
        .delete_access_key(&id)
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
            super::get_paginated_access_keys,
            super::create_access_key,
            super::delete_access_key,
        ),
        components(
            schemas(
                SysAccessKeyResponse,
                SysAccessKeyPageResponse,
                SysAccessKeyApiResponse,
                SysAccessKeyPageApiResponse,
                ListAccessKeysQuery,
                CreateAccessKeyRequest,
            )
        ),
        tags((name = "admin/access-key", description = "管理后台 - 访问密钥管理"))
    )]
    pub struct AccessKeyOpenApi;

    #[allow(dead_code)]
    pub fn openapi() -> utoipa::openapi::OpenApi {
        AccessKeyOpenApi::openapi()
    }
}
