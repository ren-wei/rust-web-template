//! 系统授权服务实现
//! 使用依赖注入模式，通过端口抽象外部依赖

use std::sync::Arc;

use async_trait::async_trait;
use axum_casbin::casbin::{CoreApi, RbacApi};
use server_global::{project_error, project_info, project_warn};
use tokio::sync::RwLock;
use tracing::instrument;

use super::errors::AuthorizationError;
use super::ports::SysAuthorizationRepositoryPort;

/// 系统授权服务 Trait
#[async_trait]
pub trait TAuthorizationService: Send + Sync {
    /// 为角色分配权限
    async fn assign_permission(
        &self,
        domain: String,
        role_id: String,
        permissions: Vec<String>,
        enforcer: Arc<RwLock<impl CoreApi + RbacApi>>,
    ) -> Result<(), AuthorizationError>;

    /// 为角色分配路由
    async fn assign_routes(
        &self,
        domain: String,
        role_id: String,
        route_ids: Vec<i32>,
    ) -> Result<(), AuthorizationError>;

    /// 为角色分配用户
    async fn assign_users(
        &self,
        role_id: String,
        user_ids: Vec<String>,
    ) -> Result<(), AuthorizationError>;
}

/// 依赖注入的系统授权服务
#[derive(Clone)]
pub struct SysAuthorizationService {
    authz_repo: Arc<dyn SysAuthorizationRepositoryPort>,
}

impl SysAuthorizationService {
    /// 创建新的系统授权服务实例
    pub fn new(authz_repo: Box<dyn SysAuthorizationRepositoryPort>) -> Self {
        Self {
            authz_repo: Arc::from(authz_repo),
        }
    }

    /// 校验域与角色，返回（域编码、角色 ID、角色编码）
    async fn check_domain_and_role(
        &self,
        domain_code: &str,
        role_id: &str,
    ) -> Result<(String, String, String), AuthorizationError> {
        let domain = self
            .authz_repo
            .find_domain_by_code(domain_code)
            .await?
            .ok_or_else(|| {
                project_warn!("Domain not found: domain_code={}", domain_code);
                AuthorizationError::DomainNotFound
            })?;

        let role_id_i32: i32 = role_id.parse().map_err(|_| {
            project_warn!("Invalid role ID: role_id={}", role_id);
            AuthorizationError::InvalidRoleId
        })?;
        let role = self
            .authz_repo
            .find_role_by_id(role_id_i32)
            .await?
            .ok_or_else(|| {
                project_warn!("Role not found: role_id={}", role_id);
                AuthorizationError::RoleNotFound
            })?;

        Ok((domain.code, role_id.to_string(), role.code))
    }

    /// 校验角色，返回角色编码
    async fn check_role(&self, role_id: &str) -> Result<String, AuthorizationError> {
        let role_id_i32: i32 = role_id.parse().map_err(|_| {
            project_warn!("Invalid role ID: role_id={}", role_id);
            AuthorizationError::InvalidRoleId
        })?;
        let role = self
            .authz_repo
            .find_role_by_id(role_id_i32)
            .await?
            .ok_or_else(|| {
                project_warn!("Role not found: role_id={}", role_id);
                AuthorizationError::RoleNotFound
            })?;

        Ok(role.code)
    }

    /// 同步角色权限到 Casbin 策略
    async fn sync_role_permissions(
        &self,
        role_code: &str,
        domain: &str,
        new_permissions: Vec<server_model::entities::sys_endpoint::Model>,
        enforcer: Arc<RwLock<impl CoreApi + RbacApi>>,
    ) -> Result<(), AuthorizationError> {
        let mut enforcer_write = enforcer.write().await;
        let existing_permissions =
            enforcer_write.get_filtered_policy(0, vec![role_code.to_string(), domain.to_string()]);

        project_info!(
            "Sync role permissions - existing policies: role_code={}, domain={}, count={}",
            role_code,
            domain,
            existing_permissions.len()
        );

        let new_policies: Vec<Vec<String>> = new_permissions
            .iter()
            .map(|perm| {
                vec![
                    role_code.to_string(),
                    domain.to_string(),
                    perm.path.clone(),
                    perm.method.clone(),
                ]
            })
            .collect();

        project_info!(
            "Sync role permissions - new policies: role_code={}, domain={}, count={}",
            role_code,
            domain,
            new_policies.len()
        );

        let existing_policies: Vec<Vec<String>> = existing_permissions
            .iter()
            .map(|perm| {
                vec![
                    perm[0].clone(),
                    perm[1].clone(),
                    perm[2].clone(),
                    perm[3].clone(),
                ]
            })
            .collect();

        project_info!(
            "Sync role permissions - policies to compare: count={}",
            existing_policies.len()
        );

        let policies_to_remove: Vec<Vec<String>> = existing_policies
            .iter()
            .filter(|policy| !new_policies.contains(policy))
            .cloned()
            .collect();

        let policies_to_add: Vec<Vec<String>> = new_policies
            .iter()
            .filter(|policy| !existing_policies.contains(policy))
            .cloned()
            .collect();

        if !policies_to_remove.is_empty() {
            enforcer_write
                .remove_policies(policies_to_remove)
                .await
                .map_err(|e| {
                    project_error!(
                        "Failed to remove role permissions: role_code={}, domain={}, error={}",
                        role_code,
                        domain,
                        e
                    );
                    AuthorizationError::CasbinError(e.to_string())
                })?;
        }

        if !policies_to_add.is_empty() {
            enforcer_write
                .add_policies(policies_to_add)
                .await
                .map_err(|e| {
                    project_error!(
                        "Failed to add role permissions: role_code={}, domain={}, error={}",
                        role_code,
                        domain,
                        e
                    );
                    AuthorizationError::CasbinError(e.to_string())
                })?;
        }

        Ok(())
    }
}

#[async_trait]
impl TAuthorizationService for SysAuthorizationService {
    #[instrument(skip_all)]
    async fn assign_permission(
        &self,
        domain: String,
        role_id: String,
        permissions: Vec<String>,
        enforcer: Arc<RwLock<impl CoreApi + RbacApi>>,
    ) -> Result<(), AuthorizationError> {
        let (domain_code, _, role_code) = self.check_domain_and_role(&domain, &role_id).await?;

        let permissions = self.authz_repo.find_endpoints_by_ids(&permissions).await?;

        if permissions.is_empty() {
            project_warn!(
                "No permissions to assign: domain={}, role_id={}",
                domain,
                role_id
            );
            return Err(AuthorizationError::PermissionsNotFound);
        }

        self.sync_role_permissions(&role_code, &domain_code, permissions, enforcer)
            .await?;

        Ok(())
    }

    #[instrument(skip_all)]
    async fn assign_routes(
        &self,
        domain: String,
        role_id: String,
        route_ids: Vec<i32>,
    ) -> Result<(), AuthorizationError> {
        let (domain_code, role_id_str, _) = self.check_domain_and_role(&domain, &role_id).await?;

        let routes = self.authz_repo.find_menus_by_ids(&route_ids).await?;

        if routes.is_empty() {
            project_warn!(
                "No routes to assign: domain={}, role_id={}",
                domain,
                role_id
            );
            return Err(AuthorizationError::RoutesNotFound);
        }

        let existing_route_ids = self
            .authz_repo
            .find_role_route_ids(&role_id_str, &domain_code)
            .await?;

        let new_route_ids: Vec<i32> = route_ids
            .iter()
            .filter(|id| !existing_route_ids.contains(id))
            .cloned()
            .collect();

        let route_ids_to_delete: Vec<i32> = existing_route_ids
            .iter()
            .filter(|id| !route_ids.contains(id))
            .cloned()
            .collect();

        if !new_route_ids.is_empty() || !route_ids_to_delete.is_empty() {
            self.authz_repo
                .replace_role_routes(
                    &role_id_str,
                    &domain_code,
                    new_route_ids,
                    route_ids_to_delete,
                )
                .await?;
        }

        Ok(())
    }

    #[instrument(skip_all)]
    async fn assign_users(
        &self,
        role_id: String,
        user_ids: Vec<String>,
    ) -> Result<(), AuthorizationError> {
        let role_id_i32: i32 = role_id.parse().map_err(|_| {
            project_warn!("Invalid role ID: role_id={}", role_id);
            AuthorizationError::InvalidRoleId
        })?;
        let _ = self.check_role(&role_id).await?;

        let users = self.authz_repo.find_users_by_ids(&user_ids).await?;

        if users.is_empty() {
            project_warn!("No users to assign: role_id={}", role_id);
            return Err(AuthorizationError::UsersNotFound);
        }

        let existing_user_ids = self.authz_repo.find_role_user_ids(role_id_i32).await?;

        let user_ids_i32: Vec<i32> = user_ids.iter().filter_map(|id| id.parse().ok()).collect();

        let new_user_ids: Vec<i32> = user_ids_i32
            .iter()
            .filter(|id| !existing_user_ids.contains(id))
            .cloned()
            .collect();

        let user_ids_to_delete: Vec<i32> = existing_user_ids
            .iter()
            .filter(|id| !user_ids_i32.contains(id))
            .cloned()
            .collect();

        if !new_user_ids.is_empty() || !user_ids_to_delete.is_empty() {
            self.authz_repo
                .replace_role_users(role_id_i32, new_user_ids, user_ids_to_delete)
                .await?;
        }

        Ok(())
    }
}
