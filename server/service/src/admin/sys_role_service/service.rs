//! 系统角色服务实现
//! 使用依赖注入模式，通过端口抽象外部依赖

use async_trait::async_trait;
use std::collections::HashMap;
use std::sync::Arc;
use tracing::instrument;

use server_core::web::page::PaginatedData;
use server_global::project_warn;
use server_model::entities::sys_role::Model as SysRoleModel;

use super::errors::RoleError;
use super::input::{CreateRoleInput, RolePageRequest, UpdateRoleInput};
use super::output::RoleOutput;
use super::ports::SysRoleRepositoryPort;
use crate::admin::helper::user_directory::UserDirectoryPort;

/// 系统角色服务 Trait
#[async_trait]
pub trait TRoleService: Send + Sync {
    /// 分页查询角色
    async fn find_paginated_roles(
        &self,
        params: RolePageRequest,
    ) -> Result<PaginatedData<RoleOutput>, RoleError>;

    /// 创建角色
    ///
    /// `operator_id` 为操作人用户 ID，写入审计字段 `created_by`
    async fn create_role(
        &self,
        input: CreateRoleInput,
        operator_id: &str,
    ) -> Result<RoleOutput, RoleError>;

    /// 获取角色详情
    async fn get_role(&self, id: &str) -> Result<RoleOutput, RoleError>;

    /// 更新角色
    async fn update_role(&self, input: UpdateRoleInput) -> Result<RoleOutput, RoleError>;

    /// 删除角色
    async fn delete_role(&self, id: &str) -> Result<(), RoleError>;
}

/// 依赖注入的系统角色服务
#[derive(Clone)]
pub struct SysRoleService {
    role_repo: Arc<dyn SysRoleRepositoryPort>,
    user_directory: Arc<dyn UserDirectoryPort>,
}

impl SysRoleService {
    /// 创建新的系统角色服务实例
    pub fn new(
        role_repo: Box<dyn SysRoleRepositoryPort>,
        user_directory: Box<dyn UserDirectoryPort>,
    ) -> Self {
        Self {
            role_repo: Arc::from(role_repo),
            user_directory: Arc::from(user_directory),
        }
    }

    /// 解析角色 ID
    fn parse_role_id(&self, id: &str) -> Result<i32, RoleError> {
        id.parse().map_err(|_| {
            project_warn!("Invalid role ID: id={}", id);
            RoleError::RoleNotFound
        })
    }

    /// 校验角色编码是否重复
    async fn check_role_exists(&self, id: Option<i32>, code: &str) -> Result<(), RoleError> {
        if self.role_repo.exists_by_code(code, id).await? {
            project_warn!("Role code already exists: code={}", code);
            return Err(RoleError::DuplicateRoleCode);
        }
        Ok(())
    }

    /// 批量解析审计字段 `created_by`（用户 ID）对应的显示名称
    async fn resolve_created_by_names(
        &self,
        roles: &[SysRoleModel],
    ) -> Result<HashMap<String, String>, RoleError> {
        let user_ids: Vec<String> = roles.iter().map(|role| role.created_by.clone()).collect();
        self.user_directory
            .find_display_names(&user_ids)
            .await
            .map_err(RoleError::from)
    }

    /// 角色实体 → 输出，并回填创建人名称
    fn build_output(role: SysRoleModel, names: &HashMap<String, String>) -> RoleOutput {
        let created_by_name = names.get(&role.created_by).cloned();
        RoleOutput::from(role).with_created_by_name(created_by_name)
    }

    /// 单个角色实体 → 输出，并回填创建人名称
    async fn output_with_creator_name(&self, role: SysRoleModel) -> Result<RoleOutput, RoleError> {
        let names = self
            .resolve_created_by_names(std::slice::from_ref(&role))
            .await?;
        Ok(Self::build_output(role, &names))
    }
}

#[async_trait]
impl TRoleService for SysRoleService {
    #[instrument(skip_all)]
    async fn find_paginated_roles(
        &self,
        params: RolePageRequest,
    ) -> Result<PaginatedData<RoleOutput>, RoleError> {
        let data = self.role_repo.find_paginated(params).await?;
        let names = self.resolve_created_by_names(&data.records).await?;

        Ok(PaginatedData {
            current: data.current,
            size: data.size,
            total: data.total,
            records: data
                .records
                .into_iter()
                .map(|role| Self::build_output(role, &names))
                .collect(),
        })
    }

    #[instrument(skip_all)]
    async fn create_role(
        &self,
        input: CreateRoleInput,
        operator_id: &str,
    ) -> Result<RoleOutput, RoleError> {
        self.check_role_exists(None, &input.code).await?;
        let role = self.role_repo.create(input, operator_id).await?;
        self.output_with_creator_name(role).await
    }

    #[instrument(skip_all)]
    async fn get_role(&self, id: &str) -> Result<RoleOutput, RoleError> {
        let id_i32 = self.parse_role_id(id)?;
        let role = self.role_repo.find_by_id(id_i32).await?.ok_or_else(|| {
            project_warn!("Role not found: id={}", id);
            RoleError::RoleNotFound
        })?;
        self.output_with_creator_name(role).await
    }

    #[instrument(skip_all)]
    async fn update_role(&self, input: UpdateRoleInput) -> Result<RoleOutput, RoleError> {
        let id_i32 = self.parse_role_id(&input.id)?;
        self.check_role_exists(Some(id_i32), &input.role.code)
            .await?;
        let role = self.role_repo.update(id_i32, input).await?;
        self.output_with_creator_name(role).await
    }

    #[instrument(skip_all)]
    async fn delete_role(&self, id: &str) -> Result<(), RoleError> {
        let id_i32 = self.parse_role_id(id)?;
        self.role_repo.delete(id_i32).await
    }
}
