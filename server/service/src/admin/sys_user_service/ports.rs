//! 系统用户服务端口定义
//! 使用端口-适配器模式进行依赖隔离

use async_trait::async_trait;
use server_core::web::page::PaginatedData;
use server_model::entities::{sys_role::Model as SysRoleModel, sys_user::Model as SysUserModel};
use std::collections::HashMap;

use super::errors::UserError;
use super::input::{CreateSysUserInput, SysUserPageRequest, UpdateSysUserInput};

/// 系统用户仓库端口
#[cfg_attr(test, mockall::automock)]
#[async_trait]
pub trait SysUserRepositoryPort: Send + Sync {
    /// 查询全部用户
    async fn find_all(&self) -> Result<Vec<SysUserModel>, UserError>;

    /// 分页查询用户
    async fn find_paginated(
        &self,
        params: SysUserPageRequest,
    ) -> Result<PaginatedData<SysUserModel>, UserError>;

    /// 判断用户名是否已存在
    async fn exists_by_username(&self, username: &str) -> Result<bool, UserError>;

    /// 根据 ID 查询用户
    async fn find_by_id(&self, id: i32) -> Result<Option<SysUserModel>, UserError>;

    /// 创建用户（内部完成密码哈希）
    ///
    /// `operator_id` 为操作人用户 ID，写入审计字段 `created_by`；
    /// `input.role_ids` 非空时在同一事务内写入角色关联
    async fn create(
        &self,
        input: CreateSysUserInput,
        operator_id: &str,
    ) -> Result<SysUserModel, UserError>;

    /// 更新用户
    ///
    /// `input.user.role_ids` 为 `Some` 时在同一事务内覆盖角色关联（空数组即清空）
    async fn update(&self, id: i32, input: UpdateSysUserInput) -> Result<SysUserModel, UserError>;

    /// 删除用户并连带清理角色关联，返回是否实际删除
    async fn delete(&self, id: i32) -> Result<bool, UserError>;

    /// 批量查询用户已绑定的角色（按用户 ID 聚合；无角色的用户不出现在结果里）
    async fn find_roles_by_user_ids(
        &self,
        user_ids: &[i32],
    ) -> Result<HashMap<i32, Vec<SysRoleModel>>, UserError>;

    /// 按 ID 查询角色
    async fn find_roles_by_ids(&self, role_ids: &[i32]) -> Result<Vec<SysRoleModel>, UserError>;
}
