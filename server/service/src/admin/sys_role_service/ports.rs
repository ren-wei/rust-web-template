//! 系统角色服务端口定义
//! 使用端口-适配器模式进行依赖隔离

use async_trait::async_trait;
use server_core::web::page::PaginatedData;
use server_model::entities::sys_role::Model as SysRoleModel;

use super::errors::RoleError;
use super::input::{CreateRoleInput, RolePageRequest, UpdateRoleInput};

/// 系统角色仓库端口
#[cfg_attr(test, mockall::automock)]
#[async_trait]
pub trait SysRoleRepositoryPort: Send + Sync {
    /// 分页查询角色
    async fn find_paginated(
        &self,
        params: RolePageRequest,
    ) -> Result<PaginatedData<SysRoleModel>, RoleError>;

    /// 判断角色编码是否已存在（可排除指定角色 ID）
    async fn exists_by_code(&self, code: &str, exclude_id: Option<i32>) -> Result<bool, RoleError>;

    /// 根据 ID 查询角色
    async fn find_by_id(&self, id: i32) -> Result<Option<SysRoleModel>, RoleError>;

    /// 创建角色
    ///
    /// `operator_id` 为操作人用户 ID，写入审计字段 `created_by`
    async fn create(
        &self,
        input: CreateRoleInput,
        operator_id: &str,
    ) -> Result<SysRoleModel, RoleError>;

    /// 更新角色
    async fn update(&self, id: i32, input: UpdateRoleInput) -> Result<SysRoleModel, RoleError>;

    /// 删除角色
    async fn delete(&self, id: i32) -> Result<(), RoleError>;
}
