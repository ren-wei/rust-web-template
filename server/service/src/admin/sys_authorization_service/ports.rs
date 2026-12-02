//! 系统授权服务端口定义
//! 使用端口-适配器模式进行依赖隔离

use async_trait::async_trait;
use server_model::entities::{
    sys_domain::Model as SysDomainModel, sys_endpoint::Model as SysEndpointModel,
    sys_menu::Model as SysMenuModel, sys_role::Model as SysRoleModel,
    sys_user::Model as SysUserModel,
};

use super::errors::AuthorizationError;

/// 系统授权仓库端口
#[cfg_attr(test, mockall::automock)]
#[async_trait]
pub trait SysAuthorizationRepositoryPort: Send + Sync {
    /// 根据域编码查询域
    async fn find_domain_by_code(
        &self,
        code: &str,
    ) -> Result<Option<SysDomainModel>, AuthorizationError>;

    /// 根据 ID 查询角色
    async fn find_role_by_id(&self, id: i32) -> Result<Option<SysRoleModel>, AuthorizationError>;

    /// 根据 ID 列表查询权限端点
    async fn find_endpoints_by_ids(
        &self,
        ids: &[String],
    ) -> Result<Vec<SysEndpointModel>, AuthorizationError>;

    /// 根据 ID 列表查询路由菜单
    async fn find_menus_by_ids(&self, ids: &[i32])
    -> Result<Vec<SysMenuModel>, AuthorizationError>;

    /// 根据 ID 列表查询用户
    async fn find_users_by_ids(
        &self,
        ids: &[String],
    ) -> Result<Vec<SysUserModel>, AuthorizationError>;

    /// 查询角色已分配的路由 ID
    async fn find_role_route_ids(
        &self,
        role_id: &str,
        domain: &str,
    ) -> Result<Vec<i32>, AuthorizationError>;

    /// 事务内替换角色的路由分配
    async fn replace_role_routes(
        &self,
        role_id: &str,
        domain: &str,
        add_ids: Vec<i32>,
        delete_ids: Vec<i32>,
    ) -> Result<(), AuthorizationError>;

    /// 查询角色已分配的用户 ID
    async fn find_role_user_ids(&self, role_id: i32) -> Result<Vec<i32>, AuthorizationError>;

    /// 事务内替换角色的用户分配
    async fn replace_role_users(
        &self,
        role_id: i32,
        add_user_ids: Vec<i32>,
        delete_user_ids: Vec<i32>,
    ) -> Result<(), AuthorizationError>;
}
