//! 系统角色 API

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
    CreateRoleInput, RolePageRequest, SysRoleService, TRoleService, UpdateRoleInput,
};
use utoipa::{IntoParams, ToSchema};
use validator::Validate;

// ==================== 请求定义 ====================

/// 角色列表查询
#[derive(Debug, Deserialize, Validate, IntoParams, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ListRolesQuery {
    /// 当前页码，默认 1
    pub current: Option<u64>,
    /// 每页大小，默认 10
    pub size: Option<u64>,
    /// 搜索关键词（角色名称）
    pub keywords: Option<String>,
}

/// 创建角色
#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct CreateRoleRequest {
    /// 父角色ID
    pub pid: String,
    /// 角色编码
    #[validate(length(
        min = 1,
        max = 50,
        message = "角色编码不能为空，且长度不能超过 50 个字符"
    ))]
    pub code: String,
    /// 角色名称
    #[validate(length(
        min = 1,
        max = 50,
        message = "角色名称不能为空，且长度不能超过 50 个字符"
    ))]
    pub name: String,
    /// 状态
    pub status: Status,
    /// 描述
    #[validate(length(max = 200, message = "描述不能超过 200 个字符"))]
    pub description: Option<String>,
}

impl From<CreateRoleRequest> for CreateRoleInput {
    fn from(request: CreateRoleRequest) -> Self {
        Self {
            pid: request.pid,
            code: request.code,
            name: request.name,
            status: request.status,
            description: request.description,
        }
    }
}

/// 更新角色
#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct UpdateRoleRequest {
    /// 角色ID
    pub id: String,
    #[serde(flatten)]
    #[schema(inline)]
    #[validate(nested)]
    pub role: CreateRoleRequest,
}

impl From<UpdateRoleRequest> for UpdateRoleInput {
    fn from(request: UpdateRoleRequest) -> Self {
        Self {
            id: request.id,
            role: request.role.into(),
        }
    }
}

// ==================== 响应定义 ====================

/// 角色响应
#[derive(Debug, Serialize, ToSchema)]
pub struct RoleResponse {
    /// 角色ID
    pub id: i32,
    /// 角色编码
    pub code: String,
    /// 角色名称
    pub name: String,
    /// 描述
    pub description: Option<String>,
    /// 父角色ID
    pub pid: String,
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

impl From<server_service::admin::RoleOutput> for RoleResponse {
    fn from(output: server_service::admin::RoleOutput) -> Self {
        Self {
            id: output.id,
            code: output.code,
            name: output.name,
            description: output.description,
            pid: output.pid,
            status: output.status,
            created_at: local_millis(output.created_at),
            created_by: output.created_by,
            created_by_name: output.created_by_name,
            updated_at: output.updated_at.map(local_millis),
            updated_by: output.updated_by,
        }
    }
}

/// 角色分页响应
#[derive(Debug, Serialize, ToSchema)]
pub struct RolePageResponse {
    pub current: u64,
    pub size: u64,
    pub total: u64,
    pub records: Vec<RoleResponse>,
}

impl From<PaginatedData<server_service::admin::RoleOutput>> for RolePageResponse {
    fn from(data: PaginatedData<server_service::admin::RoleOutput>) -> Self {
        Self {
            current: data.current,
            size: data.size,
            total: data.total,
            records: data.records.into_iter().map(Into::into).collect(),
        }
    }
}

/// 角色 API 响应包装
#[derive(Debug, Serialize, ToSchema)]
pub struct RoleApiResponse {
    pub data: Option<RoleResponse>,
}

/// 角色分页 API 响应包装
#[derive(Debug, Serialize, ToSchema)]
pub struct RolePageApiResponse {
    pub data: Option<RolePageResponse>,
}

// ==================== 接口 ====================

#[utoipa::path(
    get,
    path = "/admin/role",
    params(ListRolesQuery),
    responses(
        (status = 200, description = "角色分页列表", body = RolePageApiResponse)
    ),
    summary = "获取角色列表",
    tag = "admin/role"
)]
/// 获取角色列表
pub async fn get_paginated_roles(
    Query(query): Query<ListRolesQuery>,
    Extension(service): Extension<Arc<SysRoleService>>,
) -> Result<Res<RolePageResponse>, AppError> {
    let params = RolePageRequest {
        page_details: default_page(query.current, query.size),
        keywords: query.keywords,
    };

    service
        .find_paginated_roles(params)
        .await
        .map(|data| Res::new_data(data.into()))
        .map_err(Into::into)
}

#[utoipa::path(
    post,
    path = "/admin/role",
    request_body = CreateRoleRequest,
    responses(
        (status = 200, description = "创建角色成功", body = RoleApiResponse)
    ),
    summary = "创建角色",
    tag = "admin/role"
)]
/// 创建角色
pub async fn create_role(
    Extension(service): Extension<Arc<SysRoleService>>,
    Extension(user): Extension<User>,
    ValidatedForm(input): ValidatedForm<CreateRoleRequest>,
) -> Result<Res<RoleResponse>, AppError> {
    service
        .create_role(input.into(), &user.user_id())
        .await
        .map(|output| Res::new_data(output.into()))
        .map_err(Into::into)
}

#[utoipa::path(
    get,
    path = "/admin/role/{id}",
    params(("id" = String, Path, description = "角色ID")),
    responses(
        (status = 200, description = "角色详情", body = RoleApiResponse)
    ),
    summary = "获取角色详情",
    tag = "admin/role"
)]
/// 获取角色详情
pub async fn get_role(
    Path(id): Path<String>,
    Extension(service): Extension<Arc<SysRoleService>>,
) -> Result<Res<RoleResponse>, AppError> {
    service
        .get_role(&id)
        .await
        .map(|output| Res::new_data(output.into()))
        .map_err(Into::into)
}

#[utoipa::path(
    put,
    path = "/admin/role",
    request_body = UpdateRoleRequest,
    responses(
        (status = 200, description = "更新角色成功", body = RoleApiResponse)
    ),
    summary = "更新角色",
    tag = "admin/role"
)]
/// 更新角色
pub async fn update_role(
    Extension(service): Extension<Arc<SysRoleService>>,
    ValidatedForm(input): ValidatedForm<UpdateRoleRequest>,
) -> Result<Res<RoleResponse>, AppError> {
    service
        .update_role(input.into())
        .await
        .map(|output| Res::new_data(output.into()))
        .map_err(Into::into)
}

#[utoipa::path(
    delete,
    path = "/admin/role/{id}",
    params(("id" = String, Path, description = "角色ID")),
    responses(
        (status = 200, description = "删除角色成功")
    ),
    summary = "删除角色",
    tag = "admin/role"
)]
/// 删除角色
pub async fn delete_role(
    Path(id): Path<String>,
    Extension(service): Extension<Arc<SysRoleService>>,
) -> Result<Res<()>, AppError> {
    service
        .delete_role(&id)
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
            super::get_paginated_roles,
            super::create_role,
            super::get_role,
            super::update_role,
            super::delete_role,
        ),
        components(
            schemas(
                RoleResponse,
                RolePageResponse,
                RoleApiResponse,
                RolePageApiResponse,
                ListRolesQuery,
                CreateRoleRequest,
                UpdateRoleRequest,
            )
        ),
        tags((name = "admin/role", description = "管理后台 - 角色管理"))
    )]
    pub struct RoleOpenApi;

    #[allow(dead_code)]
    pub fn openapi() -> utoipa::openapi::OpenApi {
        RoleOpenApi::openapi()
    }
}
