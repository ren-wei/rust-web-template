//! 系统授权仓库适配器
//! 使用 SeaORM 实现授权相关的数据库操作

use async_trait::async_trait;
use sea_orm::{ColumnTrait, EntityTrait, QueryFilter, Set, TransactionTrait};

use crate::{
    admin::sys_authorization_service::{
        errors::AuthorizationError, ports::SysAuthorizationRepositoryPort,
    },
    db_helper,
};
use server_model::entities::{
    prelude::{SysDomain, SysEndpoint, SysMenu, SysRole, SysRoleMenu, SysUser, SysUserRole},
    sys_domain::Column as SysDomainColumn,
    sys_domain::Model as SysDomainModel,
    sys_endpoint::Column as SysEndpointColumn,
    sys_endpoint::Model as SysEndpointModel,
    sys_menu::Column as SysMenuColumn,
    sys_menu::Model as SysMenuModel,
    sys_role::Model as SysRoleModel,
    sys_role_menu::{ActiveModel as SysRoleMenuActiveModel, Column as SysRoleMenuColumn},
    sys_user::Model as SysUserModel,
    sys_user_role::{ActiveModel as SysUserRoleActiveModel, Column as SysUserRoleColumn},
};

/// 系统授权仓库适配器
#[derive(Clone)]
pub struct SysAuthorizationRepositoryAdapter;

impl SysAuthorizationRepositoryAdapter {
    /// 创建新的系统授权仓库适配器
    pub fn new() -> Self {
        Self
    }
}

impl Default for SysAuthorizationRepositoryAdapter {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl SysAuthorizationRepositoryPort for SysAuthorizationRepositoryAdapter {
    async fn find_domain_by_code(
        &self,
        code: &str,
    ) -> Result<Option<SysDomainModel>, AuthorizationError> {
        let db = db_helper::get_admin_db_connection().await?;
        Ok(SysDomain::find()
            .filter(SysDomainColumn::Code.eq(code))
            .one(db)
            .await?)
    }

    async fn find_role_by_id(&self, id: i32) -> Result<Option<SysRoleModel>, AuthorizationError> {
        let db = db_helper::get_admin_db_connection().await?;
        Ok(SysRole::find_by_id(id).one(db).await?)
    }

    async fn find_endpoints_by_ids(
        &self,
        ids: &[String],
    ) -> Result<Vec<SysEndpointModel>, AuthorizationError> {
        let db = db_helper::get_admin_db_connection().await?;
        Ok(SysEndpoint::find()
            .filter(SysEndpointColumn::Id.is_in(ids.to_vec()))
            .all(db)
            .await?)
    }

    async fn find_menus_by_ids(
        &self,
        ids: &[i32],
    ) -> Result<Vec<SysMenuModel>, AuthorizationError> {
        let db = db_helper::get_admin_db_connection().await?;
        Ok(SysMenu::find()
            .filter(SysMenuColumn::Id.is_in(ids.to_vec()))
            .all(db)
            .await?)
    }

    async fn find_users_by_ids(
        &self,
        ids: &[String],
    ) -> Result<Vec<SysUserModel>, AuthorizationError> {
        let db = db_helper::get_admin_db_connection().await?;
        Ok(SysUser::find()
            .filter(server_model::entities::sys_user::Column::Id.is_in(ids.to_vec()))
            .all(db)
            .await?)
    }

    async fn find_role_route_ids(
        &self,
        role_id: &str,
        domain: &str,
    ) -> Result<Vec<i32>, AuthorizationError> {
        let db = db_helper::get_admin_db_connection().await?;
        let role_routes = SysRoleMenu::find()
            .filter(
                SysRoleMenuColumn::RoleId
                    .eq(role_id)
                    .and(SysRoleMenuColumn::Domain.eq(domain)),
            )
            .all(db)
            .await?;
        Ok(role_routes.iter().map(|r| r.menu_id).collect())
    }

    async fn replace_role_routes(
        &self,
        role_id: &str,
        domain: &str,
        add_ids: Vec<i32>,
        delete_ids: Vec<i32>,
    ) -> Result<(), AuthorizationError> {
        let db = db_helper::get_admin_db_connection().await?;
        let txn = db.begin().await?;

        if !add_ids.is_empty() {
            let role_menus: Vec<SysRoleMenuActiveModel> = add_ids
                .iter()
                .map(|menu_id| SysRoleMenuActiveModel {
                    role_id: Set(role_id.to_string()),
                    menu_id: Set(*menu_id),
                    domain: Set(domain.to_string()),
                })
                .collect();

            SysRoleMenu::insert_many(role_menus).exec(&txn).await?;
        }

        if !delete_ids.is_empty() {
            SysRoleMenu::delete_many()
                .filter(
                    SysRoleMenuColumn::RoleId
                        .eq(role_id)
                        .and(SysRoleMenuColumn::Domain.eq(domain))
                        .and(SysRoleMenuColumn::MenuId.is_in(delete_ids)),
                )
                .exec(&txn)
                .await?;
        }

        txn.commit().await?;
        Ok(())
    }

    async fn find_role_user_ids(&self, role_id: i32) -> Result<Vec<i32>, AuthorizationError> {
        let db = db_helper::get_admin_db_connection().await?;
        let existing_user_roles = SysUserRole::find()
            .filter(SysUserRoleColumn::RoleId.eq(role_id))
            .all(db)
            .await?;
        Ok(existing_user_roles.iter().map(|r| r.user_id).collect())
    }

    async fn replace_role_users(
        &self,
        role_id: i32,
        add_user_ids: Vec<i32>,
        delete_user_ids: Vec<i32>,
    ) -> Result<(), AuthorizationError> {
        let db = db_helper::get_admin_db_connection().await?;
        let txn = db.begin().await?;

        if !add_user_ids.is_empty() {
            let user_roles: Vec<SysUserRoleActiveModel> = add_user_ids
                .iter()
                .map(|user_id| SysUserRoleActiveModel {
                    role_id: Set(role_id),
                    user_id: Set(*user_id),
                })
                .collect();

            SysUserRole::insert_many(user_roles).exec(&txn).await?;
        }

        if !delete_user_ids.is_empty() {
            SysUserRole::delete_many()
                .filter(
                    SysUserRoleColumn::RoleId
                        .eq(role_id)
                        .and(SysUserRoleColumn::UserId.is_in(delete_user_ids)),
                )
                .exec(&txn)
                .await?;
        }

        txn.commit().await?;
        Ok(())
    }
}
