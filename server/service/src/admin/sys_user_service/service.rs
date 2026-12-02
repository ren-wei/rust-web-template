//! 系统用户服务实现
//! 使用依赖注入模式，通过端口抽象外部依赖

use async_trait::async_trait;
use std::collections::HashMap;
use std::sync::Arc;
use tracing::instrument;

use server_constant::definition::consts::BUILT_IN_DOMAIN_CODE;
use server_core::web::page::PaginatedData;
use server_global::project_warn;
use server_model::entities::sys_user::Model as SysUserModel;

use super::errors::UserError;
use super::input::{CreateSysUserInput, SysUserPageRequest, UpdateSysUserInput};
use super::output::{UserRoleOutput, UserWithoutPassword};
use super::ports::SysUserRepositoryPort;
use crate::admin::helper::user_directory::UserDirectoryPort;

/// 系统用户服务 Trait
#[async_trait]
pub trait TUserService: Send + Sync {
    /// 查询全部用户
    async fn find_all(&self) -> Result<Vec<UserWithoutPassword>, UserError>;

    /// 分页查询用户
    async fn find_paginated_users(
        &self,
        params: SysUserPageRequest,
    ) -> Result<PaginatedData<UserWithoutPassword>, UserError>;

    /// 创建用户
    ///
    /// `operator_id` 为操作人用户 ID，写入审计字段 `created_by`
    async fn create_user(
        &self,
        input: CreateSysUserInput,
        operator_id: &str,
    ) -> Result<UserWithoutPassword, UserError>;

    /// 获取用户详情
    async fn get_user(&self, id: &str) -> Result<UserWithoutPassword, UserError>;

    /// 更新用户
    async fn update_user(
        &self,
        input: UpdateSysUserInput,
    ) -> Result<UserWithoutPassword, UserError>;

    /// 删除用户
    async fn delete_user(&self, id: &str) -> Result<(), UserError>;
}

/// 依赖注入的系统用户服务
#[derive(Clone)]
pub struct SysUserService {
    user_repo: Arc<dyn SysUserRepositoryPort>,
    user_directory: Arc<dyn UserDirectoryPort>,
}

impl SysUserService {
    /// 创建新的系统用户服务实例
    pub fn new(
        user_repo: Box<dyn SysUserRepositoryPort>,
        user_directory: Box<dyn UserDirectoryPort>,
    ) -> Self {
        Self {
            user_repo: Arc::from(user_repo),
            user_directory: Arc::from(user_directory),
        }
    }

    /// 解析用户 ID
    fn parse_user_id(&self, id: &str) -> Result<i32, UserError> {
        id.parse().map_err(|_| {
            project_warn!("Invalid user ID: id={}", id);
            UserError::UserNotFound
        })
    }

    /// 系统已收敛为单域，账号只能归属内置域
    fn check_domain_allowed(domain: &str) -> Result<(), UserError> {
        if domain != BUILT_IN_DOMAIN_CODE {
            project_warn!(
                "System accounts can only belong to the built-in domain: domain={}",
                domain
            );
            return Err(UserError::DomainNotAllowed);
        }
        Ok(())
    }

    /// 校验用户名是否唯一
    async fn check_username_unique(&self, username: &str) -> Result<(), UserError> {
        if self.user_repo.exists_by_username(username).await? {
            project_warn!("Username already exists: username={}", username);
            return Err(UserError::UsernameAlreadyExists);
        }
        Ok(())
    }

    /// 角色 ID 去重
    fn normalize_role_ids(role_ids: &[i32]) -> Vec<i32> {
        let mut ids = role_ids.to_vec();
        ids.sort_unstable();
        ids.dedup();
        ids
    }

    /// 校验角色是否存在，并返回去重后的角色 ID
    async fn resolve_role_ids(&self, role_ids: &[i32]) -> Result<Vec<i32>, UserError> {
        let ids = Self::normalize_role_ids(role_ids);
        if ids.is_empty() {
            return Ok(ids);
        }

        let roles = self.user_repo.find_roles_by_ids(&ids).await?;
        if roles.len() != ids.len() {
            project_warn!("Roles not found: role_ids={:?}", ids);
            return Err(UserError::RoleNotFound);
        }

        Ok(ids)
    }

    /// 批量解析审计字段 `created_by`（用户 ID）对应的显示名称
    async fn resolve_created_by_names(
        &self,
        users: &[SysUserModel],
    ) -> Result<HashMap<String, String>, UserError> {
        let user_ids: Vec<String> = users.iter().map(|user| user.created_by.clone()).collect();
        self.user_directory
            .find_display_names(&user_ids)
            .await
            .map_err(UserError::from)
    }

    /// 批量把用户实体转成输出，并回填创建人名称与已绑定角色
    async fn build_outputs(
        &self,
        users: Vec<SysUserModel>,
    ) -> Result<Vec<UserWithoutPassword>, UserError> {
        let names = self.resolve_created_by_names(&users).await?;
        let user_ids: Vec<i32> = users.iter().map(|user| user.id).collect();
        let mut roles_by_user = self.user_repo.find_roles_by_user_ids(&user_ids).await?;

        Ok(users
            .into_iter()
            .map(|user| {
                let created_by_name = names.get(&user.created_by).cloned();
                let roles = roles_by_user
                    .remove(&user.id)
                    .unwrap_or_default()
                    .into_iter()
                    .map(UserRoleOutput::from)
                    .collect();
                UserWithoutPassword::from(user)
                    .with_created_by_name(created_by_name)
                    .with_roles(roles)
            })
            .collect())
    }

    /// 单个用户实体 → 输出，并回填创建人名称与已绑定角色
    async fn output_of(&self, user: SysUserModel) -> Result<UserWithoutPassword, UserError> {
        self.build_outputs(vec![user])
            .await?
            .pop()
            .ok_or(UserError::UserNotFound)
    }
}

#[async_trait]
impl TUserService for SysUserService {
    #[instrument(skip_all)]
    async fn find_all(&self) -> Result<Vec<UserWithoutPassword>, UserError> {
        let users = self.user_repo.find_all().await?;
        self.build_outputs(users).await
    }

    #[instrument(skip_all)]
    async fn find_paginated_users(
        &self,
        params: SysUserPageRequest,
    ) -> Result<PaginatedData<UserWithoutPassword>, UserError> {
        let data = self.user_repo.find_paginated(params).await?;

        Ok(PaginatedData {
            current: data.current,
            size: data.size,
            total: data.total,
            records: self.build_outputs(data.records).await?,
        })
    }

    #[instrument(skip_all)]
    async fn create_user(
        &self,
        mut input: CreateSysUserInput,
        operator_id: &str,
    ) -> Result<UserWithoutPassword, UserError> {
        Self::check_domain_allowed(&input.domain)?;
        self.check_username_unique(&input.username).await?;

        let role_ids = self
            .resolve_role_ids(input.role_ids.as_deref().unwrap_or_default())
            .await?;
        input.role_ids = Some(role_ids);

        let user = self.user_repo.create(input, operator_id).await?;
        self.output_of(user).await
    }

    #[instrument(skip_all)]
    async fn get_user(&self, id: &str) -> Result<UserWithoutPassword, UserError> {
        let id_i32 = self.parse_user_id(id)?;
        let user = self.user_repo.find_by_id(id_i32).await?.ok_or_else(|| {
            project_warn!("User not found: id={}", id);
            UserError::UserNotFound
        })?;
        self.output_of(user).await
    }

    #[instrument(skip_all)]
    async fn update_user(
        &self,
        mut input: UpdateSysUserInput,
    ) -> Result<UserWithoutPassword, UserError> {
        Self::check_domain_allowed(&input.user.domain)?;

        let id_i32 = self.parse_user_id(&input.id)?;
        let existing_user = self.user_repo.find_by_id(id_i32).await?.ok_or_else(|| {
            project_warn!("User not found: id={}", input.id);
            UserError::UserNotFound
        })?;

        if input.user.username != existing_user.username {
            self.check_username_unique(&input.user.username).await?;
        }

        // `None` 表示本次不调整角色
        if let Some(role_ids) = input.user.role_ids.as_deref() {
            input.user.role_ids = Some(self.resolve_role_ids(role_ids).await?);
        }

        let updated_user = self.user_repo.update(id_i32, input).await?;
        self.output_of(updated_user).await
    }

    #[instrument(skip_all)]
    async fn delete_user(&self, id: &str) -> Result<(), UserError> {
        let id_i32 = self.parse_user_id(id)?;
        let existing_user = self.user_repo.find_by_id(id_i32).await?.ok_or_else(|| {
            project_warn!("User to delete not found: id={}", id);
            UserError::UserNotFound
        })?;

        // 预置账号（built_in = true，模板只带 root）不允许删除
        if existing_user.built_in {
            project_warn!(
                "Preset accounts cannot be deleted: id={}, username={}",
                id,
                existing_user.username
            );
            return Err(UserError::BuiltInUserNotAllowed);
        }

        let deleted = self.user_repo.delete(id_i32).await?;
        if !deleted {
            project_warn!("User to delete not found: id={}", id);
            return Err(UserError::UserNotFound);
        }

        Ok(())
    }
}
