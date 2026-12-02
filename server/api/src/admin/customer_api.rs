//! 用户运营管理 API（用户管理）

use std::sync::Arc;

use axum::{Extension, extract::Path};
use serde::{Deserialize, Serialize};
use server_core::web::{
    error::AppError,
    res::Res,
    validator::{ValidatedForm, ValidatedQuery},
};
use server_model::entities::sea_orm_active_enums::Status;
use server_service::admin::customer_service::{
    CustomerService, TCustomerService, input::CustomerPageRequest, output::CustomerUserOutput,
};
use utoipa::IntoParams;
use utoipa::ToSchema;
use validator::Validate;

// ==================== 请求定义 ====================

/// 用户列表查询
#[derive(Debug, Deserialize, Validate, IntoParams, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ListCustomersQuery {
    /// 当前页码，默认 1
    pub current: Option<u64>,
    /// 每页大小，默认 10
    pub size: Option<u64>,
    /// 搜索关键词（用户名/邮箱/手机号）
    pub keywords: Option<String>,
    /// 状态筛选
    pub status: Option<Status>,
}

/// 更新用户状态请求
#[derive(Debug, Deserialize, Validate, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct UpdateCustomerStatusRequest {
    /// 目标状态（仅支持 enabled / banned）
    pub status: Status,
}

// ==================== 响应定义 ====================

/// 用户信息响应
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct CustomerUserResponse {
    pub id: i32,
    pub username: String,
    pub avatar: Option<String>,
    pub email: Option<String>,
    pub phone_number: Option<String>,
    pub status: Status,
    /// 创建时间（时间戳，毫秒）
    pub created_at: u64,
    /// 最近登录（时间戳，毫秒）
    pub last_login_at: Option<u64>,
    /// 最近在线：5 分钟内发过请求
    pub is_online: bool,
}

/// 用户分页响应
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct CustomerUserPageResponse {
    pub current: u64,
    pub size: u64,
    pub total: u64,
    pub records: Vec<CustomerUserResponse>,
}

/// 用户信息 API 响应包装
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct CustomerUserApiResponse {
    pub data: Option<CustomerUserResponse>,
}

/// 用户分页 API 响应包装
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct CustomerUserPageApiResponse {
    pub data: Option<CustomerUserPageResponse>,
}

// ==================== From 转换 ====================

impl From<CustomerUserOutput> for CustomerUserResponse {
    fn from(output: CustomerUserOutput) -> Self {
        Self {
            id: output.id,
            username: output.username,
            avatar: output.avatar,
            email: output.email,
            phone_number: output.phone_number,
            status: output.status,
            created_at: output.created_at,
            last_login_at: output.last_login_at,
            is_online: output.is_online,
        }
    }
}

// ==================== 处理器 ====================

fn default_page(current: Option<u64>, size: Option<u64>) -> server_core::web::page::PageRequest {
    server_core::web::page::PageRequest {
        current: current.unwrap_or(1),
        size: size.unwrap_or(10),
    }
}

#[utoipa::path(
    get,
    path = "/admin/customer",
    params(ListCustomersQuery),
    responses(
        (status = 200, description = "用户分页列表", body = CustomerUserPageApiResponse)
    ),
    summary = "用户分页列表",
    tag = "admin/customer"
)]
/// 用户分页列表
pub async fn list_customers(
    Extension(service): Extension<Arc<CustomerService>>,
    ValidatedQuery(query): ValidatedQuery<ListCustomersQuery>,
) -> Result<Res<CustomerUserPageResponse>, AppError> {
    let page = service
        .list_users(CustomerPageRequest {
            page_details: default_page(query.current, query.size),
            keywords: query.keywords,
            status: query.status,
        })
        .await?;

    let records = page.records.into_iter().map(Into::into).collect();
    Ok(Res::new_data(CustomerUserPageResponse {
        current: page.current,
        size: page.size,
        total: page.total,
        records,
    }))
}

#[utoipa::path(
    get,
    path = "/admin/customer/{id}",
    params(("id" = i32, Path, description = "用户ID")),
    responses(
        (status = 200, description = "用户详情", body = CustomerUserApiResponse)
    ),
    summary = "用户详情",
    tag = "admin/customer"
)]
/// 用户详情
pub async fn get_customer(
    Extension(service): Extension<Arc<CustomerService>>,
    Path(id): Path<i32>,
) -> Result<Res<CustomerUserResponse>, AppError> {
    let output = service.get_user(id).await?;
    Ok(Res::new_data(output.into()))
}

#[utoipa::path(
    put,
    path = "/admin/customer/{id}/status",
    params(("id" = i32, Path, description = "用户ID")),
    request_body = UpdateCustomerStatusRequest,
    responses(
        (status = 200, description = "更新用户状态成功", body = CustomerUserApiResponse)
    ),
    summary = "启用/禁用用户",
    tag = "admin/customer"
)]
/// 启用/禁用用户
pub async fn update_customer_status(
    Extension(service): Extension<Arc<CustomerService>>,
    Path(id): Path<i32>,
    ValidatedForm(input): ValidatedForm<UpdateCustomerStatusRequest>,
) -> Result<Res<CustomerUserResponse>, AppError> {
    let output = service.update_status(id, input.status).await?;
    Ok(Res::new_data(output.into()))
}

// ==================== OpenAPI ====================

#[allow(non_snake_case)]
pub mod openapi {
    use utoipa::OpenApi;

    use super::*;

    #[derive(OpenApi)]
    #[openapi(
        paths(
            super::list_customers,
            super::get_customer,
            super::update_customer_status,
        ),
        components(
            schemas(
                CustomerUserResponse,
                CustomerUserPageResponse,
                CustomerUserApiResponse,
                CustomerUserPageApiResponse,
                ListCustomersQuery,
                UpdateCustomerStatusRequest,
            )
        ),
        tags((name = "admin/customer", description = "用户运营管理"))
    )]
    pub struct CustomerOpenApi;
}
