//! 系统用户 API

use std::sync::Arc;

use axum::{
    Extension,
    extract::{Path, Query},
};
use axum_casbin::{CasbinAxumLayer, casbin::MgmtApi};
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
    CreateSysUserInput, SysUserPageRequest, SysUserService, TUserService, UpdateSysUserInput,
};
use utoipa::{IntoParams, ToSchema};
use validator::Validate;

// ==================== 请求定义 ====================

/// 系统用户列表查询
#[derive(Debug, Deserialize, Validate, IntoParams, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ListUsersQuery {
    /// 当前页码，默认 1
    pub current: Option<u64>,
    /// 每页大小，默认 10
    pub size: Option<u64>,
    /// 搜索关键词（用户名）
    pub keywords: Option<String>,
}

/// 创建系统用户
#[derive(Debug, Deserialize, Validate, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct CreateUserRequest {
    /// 所属域
    pub domain: String,
    /// 用户名
    #[validate(length(
        min = 1,
        max = 50,
        message = "用户名不能为空，且长度不能超过 50 个字符"
    ))]
    pub username: String,
    /// 密码
    #[validate(length(
        min = 6,
        max = 100,
        message = "密码不能为空，且长度需在 6~100 个字符之间"
    ))]
    pub password: String,
    /// 昵称
    #[validate(length(min = 1, max = 50, message = "昵称不能为空，且长度不能超过 50 个字符"))]
    pub nick_name: String,
    /// 头像
    pub avatar: Option<String>,
    /// 邮箱
    #[validate(email(message = "邮箱格式不正确"))]
    pub email: Option<String>,
    /// 手机号
    #[validate(length(max = 20, message = "手机号不能超过 20 个字符"))]
    pub phone_number: Option<String>,
    /// 状态
    pub status: Status,
    /// 角色 ID 列表
    ///
    /// 创建时缺省表示不分配角色；更新时缺省（`None`）表示保持原有角色，
    /// 传空数组表示清空角色。
    pub role_ids: Option<Vec<i32>>,
}

impl From<CreateUserRequest> for CreateSysUserInput {
    fn from(request: CreateUserRequest) -> Self {
        Self {
            domain: request.domain,
            username: request.username,
            password: request.password,
            nick_name: request.nick_name,
            avatar: request.avatar,
            email: request.email,
            phone_number: request.phone_number,
            status: request.status,
            role_ids: request.role_ids,
        }
    }
}

/// 更新系统用户
#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct UpdateUserRequest {
    /// 用户ID
    pub id: String,
    #[serde(flatten)]
    #[schema(inline)]
    #[validate(nested)]
    pub user: CreateUserRequest,
}

impl From<UpdateUserRequest> for UpdateSysUserInput {
    fn from(request: UpdateUserRequest) -> Self {
        Self {
            id: request.id,
            user: request.user.into(),
        }
    }
}

// ==================== 响应定义 ====================

/// 系统用户响应（不含密码）
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct SysUserResponse {
    /// 用户 ID
    pub id: String,
    /// 所属域
    pub domain: String,
    /// 用户名
    pub username: String,
    /// 预置账号标记（系统初始化写入，不允许删除）
    pub built_in: bool,
    /// 昵称
    pub nick_name: String,
    /// 头像
    pub avatar: Option<String>,
    /// 邮箱
    pub email: Option<String>,
    /// 手机号
    pub phone_number: Option<String>,
    /// 状态
    pub status: Status,
    /// 已绑定的角色；登录时解析成 JWT 的 role 声明，改完需重新登录才会生效
    pub roles: Vec<UserRoleResponse>,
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

/// 用户绑定的角色
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct UserRoleResponse {
    /// 角色ID
    pub id: i32,
    /// 角色编码
    pub code: String,
    /// 角色名称
    pub name: String,
}

impl From<server_service::admin::UserRoleOutput> for UserRoleResponse {
    fn from(output: server_service::admin::UserRoleOutput) -> Self {
        Self {
            id: output.id,
            code: output.code,
            name: output.name,
        }
    }
}

impl From<server_service::admin::UserWithoutPassword> for SysUserResponse {
    fn from(output: server_service::admin::UserWithoutPassword) -> Self {
        Self {
            id: output.id,
            domain: output.domain,
            username: output.username,
            built_in: output.built_in,
            nick_name: output.nick_name,
            avatar: output.avatar,
            email: output.email,
            phone_number: output.phone_number,
            status: output.status,
            roles: output.roles.into_iter().map(Into::into).collect(),
            created_at: output.created_at,
            created_by: output.created_by,
            created_by_name: output.created_by_name,
            updated_at: output.updated_at,
            updated_by: output.updated_by,
        }
    }
}

/// 系统用户分页响应
#[derive(Debug, Serialize, ToSchema)]
pub struct UserPageResponse {
    pub current: u64,
    pub size: u64,
    pub total: u64,
    pub records: Vec<SysUserResponse>,
}

impl From<PaginatedData<server_service::admin::UserWithoutPassword>> for UserPageResponse {
    fn from(data: PaginatedData<server_service::admin::UserWithoutPassword>) -> Self {
        Self {
            current: data.current,
            size: data.size,
            total: data.total,
            records: data.records.into_iter().map(Into::into).collect(),
        }
    }
}

/// 系统用户 API 响应包装
#[derive(Debug, Serialize, ToSchema)]
pub struct UserApiResponse {
    pub data: Option<SysUserResponse>,
}

/// 系统用户列表 API 响应包装
#[derive(Debug, Serialize, ToSchema)]
pub struct UserListApiResponse {
    pub data: Option<Vec<SysUserResponse>>,
}

/// 系统用户分页 API 响应包装
#[derive(Debug, Serialize, ToSchema)]
pub struct UserPageApiResponse {
    pub data: Option<UserPageResponse>,
}

// ==================== 接口 ====================

/// 移除用户策略（调试用，未纳入开放接口文档）
pub async fn remove_policies(
    Extension(mut cache_enforcer): Extension<CasbinAxumLayer>,
) -> Res<bool> {
    let enforcer = cache_enforcer.get_enforcer();
    let mut enforcer_write = enforcer.write().await;
    let rule = vec![
        "1".to_string(),
        "built-in".to_string(),
        "/user/users".to_string(),
        "GET".to_string(),
    ];
    let _ = enforcer_write.remove_policies(vec![rule]).await;
    Res::new_data(true)
}

/// 添加用户策略（调试用，未纳入开放接口文档）
pub async fn add_policies(Extension(mut cache_enforcer): Extension<CasbinAxumLayer>) -> Res<bool> {
    let enforcer = cache_enforcer.get_enforcer();
    let mut enforcer_write = enforcer.write().await;
    let rule = vec![
        "1".to_string(),
        "built-in".to_string(),
        "/user/users".to_string(),
        "GET".to_string(),
    ];
    let _ = enforcer_write.add_policy(rule).await;
    Res::new_data(true)
}

#[utoipa::path(
    get,
    path = "/admin/user/users",
    responses(
        (status = 200, description = "全部系统账号", body = UserListApiResponse)
    ),
    summary = "获取所有用户",
    tag = "admin/user"
)]
/// 获取所有用户
pub async fn get_all_users(
    Extension(service): Extension<Arc<SysUserService>>,
) -> Result<Res<Vec<SysUserResponse>>, AppError> {
    service
        .find_all()
        .await
        .map(|users| Res::new_data(users.into_iter().map(Into::into).collect()))
        .map_err(Into::into)
}

#[utoipa::path(
    get,
    path = "/admin/user",
    params(ListUsersQuery),
    responses(
        (status = 200, description = "系统账号分页列表", body = UserPageApiResponse)
    ),
    summary = "获取用户列表",
    tag = "admin/user"
)]
/// 获取用户列表
pub async fn get_paginated_users(
    Query(query): Query<ListUsersQuery>,
    Extension(service): Extension<Arc<SysUserService>>,
    _user: User,
) -> Result<Res<UserPageResponse>, AppError> {
    let params = SysUserPageRequest {
        page_details: default_page(query.current, query.size),
        keywords: query.keywords,
    };

    service
        .find_paginated_users(params)
        .await
        .map(|data| Res::new_data(data.into()))
        .map_err(Into::into)
}

#[utoipa::path(
    post,
    path = "/admin/user",
    request_body = CreateUserRequest,
    responses(
        (status = 200, description = "创建用户成功", body = UserApiResponse)
    ),
    summary = "创建用户",
    tag = "admin/user"
)]
/// 创建用户
pub async fn create_user(
    Extension(service): Extension<Arc<SysUserService>>,
    Extension(user): Extension<User>,
    ValidatedForm(input): ValidatedForm<CreateUserRequest>,
) -> Result<Res<SysUserResponse>, AppError> {
    service
        .create_user(input.into(), &user.user_id())
        .await
        .map(|output| Res::new_data(output.into()))
        .map_err(Into::into)
}

#[utoipa::path(
    get,
    path = "/admin/user/{id}",
    params(("id" = String, Path, description = "用户ID")),
    responses(
        (status = 200, description = "用户详情", body = UserApiResponse)
    ),
    summary = "获取用户详情",
    tag = "admin/user"
)]
/// 获取用户详情
pub async fn get_user(
    Path(id): Path<String>,
    Extension(service): Extension<Arc<SysUserService>>,
) -> Result<Res<SysUserResponse>, AppError> {
    service
        .get_user(&id)
        .await
        .map(|output| Res::new_data(output.into()))
        .map_err(Into::into)
}

#[utoipa::path(
    put,
    path = "/admin/user",
    request_body = UpdateUserRequest,
    responses(
        (status = 200, description = "更新用户成功", body = UserApiResponse)
    ),
    summary = "更新用户",
    tag = "admin/user"
)]
/// 更新用户
pub async fn update_user(
    Extension(service): Extension<Arc<SysUserService>>,
    ValidatedForm(input): ValidatedForm<UpdateUserRequest>,
) -> Result<Res<SysUserResponse>, AppError> {
    service
        .update_user(input.into())
        .await
        .map(|output| Res::new_data(output.into()))
        .map_err(Into::into)
}

#[utoipa::path(
    delete,
    path = "/admin/user/{id}",
    params(("id" = String, Path, description = "用户ID")),
    responses(
        (status = 200, description = "删除用户成功")
    ),
    summary = "删除用户",
    tag = "admin/user"
)]
/// 删除用户
pub async fn delete_user(
    Path(id): Path<String>,
    Extension(service): Extension<Arc<SysUserService>>,
) -> Result<Res<()>, AppError> {
    service
        .delete_user(&id)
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
            super::get_all_users,
            super::get_paginated_users,
            super::create_user,
            super::get_user,
            super::update_user,
            super::delete_user,
        ),
        components(
            schemas(
                SysUserResponse,
                UserRoleResponse,
                UserPageResponse,
                UserApiResponse,
                UserListApiResponse,
                UserPageApiResponse,
                ListUsersQuery,
                CreateUserRequest,
                UpdateUserRequest,
            )
        ),
        tags((name = "admin/user", description = "管理后台 - 用户管理"))
    )]
    pub struct UserOpenApi;

    #[allow(dead_code)]
    pub fn openapi() -> utoipa::openapi::OpenApi {
        UserOpenApi::openapi()
    }
}
