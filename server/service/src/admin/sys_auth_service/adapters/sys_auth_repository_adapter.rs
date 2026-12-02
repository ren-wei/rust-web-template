//! 系统认证数据适配器
//! 使用 SeaORM 实现后台登录与路由查询所需的数据库操作

use async_trait::async_trait;
use chrono::{Local, NaiveDateTime};
use sea_orm::{
    ActiveModelTrait, ColumnTrait, EntityTrait, QueryFilter, QueryOrder, QuerySelect, Set,
    TransactionTrait,
};
use server_constant::definition::consts::TokenStatus;

use crate::{
    admin::sys_auth_service::{
        errors::AuthError,
        ports::{RefreshTokenRecord, RotateRefreshTokenInput, SysAuthRepositoryPort},
    },
    db_helper,
};
use server_model::entities::{
    prelude::{SysMenu, SysRole, SysTokens, SysUser, SysUserRole},
    sea_orm_active_enums::Status,
    sys_domain::{Column as SysDomainColumn, Entity as SysDomainEntity},
    sys_menu::{Column as SysMenuColumn, Model as SysMenuModel},
    sys_role::Column as SysRoleColumn,
    sys_role_menu::{Column as SysRoleMenuColumn, Entity as SysRoleMenuEntity},
    sys_tokens::{ActiveModel as SysTokensActiveModel, Column as SysTokensColumn},
    sys_user::Column as SysUserColumn,
    sys_user_role::Column as SysUserRoleColumn,
};

/// 系统认证数据适配器
#[derive(Clone)]
pub struct SysAuthRepositoryAdapter;

impl SysAuthRepositoryAdapter {
    /// 创建新的系统认证数据适配器
    pub fn new() -> Self {
        Self
    }
}

impl Default for SysAuthRepositoryAdapter {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl SysAuthRepositoryPort for SysAuthRepositoryAdapter {
    async fn find_user(
        &self,
        identifier: &str,
    ) -> Result<Option<(server_model::entities::sys_user::Model, String)>, AuthError> {
        let db = db_helper::get_admin_db_connection().await?;

        let sys_user = match SysUser::find()
            .filter(SysUserColumn::Username.eq(identifier))
            .one(db)
            .await?
        {
            Some(user) => user,
            None => return Ok(None),
        };

        // 补查域名称；域行缺失时以账号上的域编码兜底，不阻塞登录
        let domain_name = SysDomainEntity::find()
            .select_only()
            .column(SysDomainColumn::Name)
            .filter(SysDomainColumn::Code.eq(sys_user.domain.as_str()))
            .into_tuple::<String>()
            .one(db)
            .await?
            .unwrap_or_default();

        Ok(Some((sys_user, domain_name)))
    }

    async fn find_user_by_id(
        &self,
        user_id: i32,
    ) -> Result<Option<server_model::entities::sys_user::Model>, AuthError> {
        let db = db_helper::get_admin_db_connection().await?;
        Ok(SysUser::find_by_id(user_id).one(db).await?)
    }

    async fn find_role_codes_by_user_id(&self, user_id: i32) -> Result<Vec<String>, AuthError> {
        let db = db_helper::get_admin_db_connection().await?;

        let role_ids: Vec<i32> = SysUserRole::find()
            .select_only()
            .column(SysUserRoleColumn::RoleId)
            .filter(SysUserRoleColumn::UserId.eq(user_id))
            .into_tuple::<i32>()
            .all(db)
            .await?;

        if role_ids.is_empty() {
            return Ok(vec![]);
        }

        let role_codes: Vec<String> = SysRole::find()
            .select_only()
            .column(SysRoleColumn::Code)
            .filter(SysRoleColumn::Id.is_in(role_ids))
            .into_tuple::<String>()
            .all(db)
            .await?;

        Ok(role_codes)
    }

    async fn find_active_refresh_token(
        &self,
        refresh_token: &str,
        not_before: NaiveDateTime,
    ) -> Result<Option<RefreshTokenRecord>, AuthError> {
        let db = db_helper::get_admin_db_connection().await?;
        let row = SysTokens::find()
            .filter(SysTokensColumn::RefreshToken.eq(refresh_token))
            .filter(SysTokensColumn::Status.eq(TokenStatus::Active.to_string()))
            .filter(SysTokensColumn::CreatedAt.gte(not_before))
            .order_by_desc(SysTokensColumn::Id)
            .one(db)
            .await?;

        Ok(row.map(|row| RefreshTokenRecord {
            user_id: row.user_id,
            username: row.username,
            domain: row.domain,
        }))
    }

    async fn rotate_refresh_token(
        &self,
        old_refresh_token: &str,
        input: RotateRefreshTokenInput,
    ) -> Result<bool, AuthError> {
        let db = db_helper::get_admin_db_connection().await?;
        let txn = db.begin().await?;

        let old = SysTokens::find()
            .filter(SysTokensColumn::RefreshToken.eq(old_refresh_token))
            .filter(SysTokensColumn::Status.eq(TokenStatus::Active.to_string()))
            .one(&txn)
            .await?;

        let Some(old) = old else {
            txn.rollback().await?;
            return Ok(false);
        };

        let mut old_active: server_model::entities::sys_tokens::ActiveModel = old.into();
        old_active.status = Set(TokenStatus::Refreshed.to_string());
        old_active.update(&txn).await?;

        let now = Local::now().naive_local();
        SysTokensActiveModel {
            access_token: Set(input.access_token),
            refresh_token: Set(input.refresh_token),
            status: Set(TokenStatus::Active.to_string()),
            user_id: Set(input.user_id.clone()),
            username: Set(input.username),
            domain: Set(input.domain),
            login_time: Set(now),
            ip: Set(input.client_ip),
            port: Set(input.client_port),
            address: Set(input.address),
            user_agent: Set(input.user_agent),
            request_id: Set(input.request_id),
            r#type: Set(input.login_type),
            created_at: Set(now),
            created_by: Set(input.user_id),
            ..Default::default()
        }
        .insert(&txn)
        .await?;

        txn.commit().await?;
        Ok(true)
    }

    async fn find_role_ids_by_codes(&self, role_codes: &[String]) -> Result<Vec<i32>, AuthError> {
        let db = db_helper::get_admin_db_connection().await?;
        let role_ids: Vec<i32> = SysRole::find()
            .select_only()
            .column(SysRoleColumn::Id)
            .filter(SysRoleColumn::Code.is_in(role_codes.to_vec()))
            .into_tuple::<i32>()
            .all(db)
            .await?;
        Ok(role_ids)
    }

    async fn find_menu_ids_by_role_ids(
        &self,
        role_ids: &[String],
        domain: &str,
    ) -> Result<Vec<i32>, AuthError> {
        let db = db_helper::get_admin_db_connection().await?;
        let menu_ids = SysRoleMenuEntity::find()
            .select_only()
            .column(SysRoleMenuColumn::MenuId)
            .filter(SysRoleMenuColumn::RoleId.is_in(role_ids.to_vec()))
            .filter(SysRoleMenuColumn::Domain.eq(domain))
            .distinct()
            .into_tuple::<i32>()
            .all(db)
            .await?;
        Ok(menu_ids)
    }

    async fn find_menus_by_ids(&self, menu_ids: &[i32]) -> Result<Vec<SysMenuModel>, AuthError> {
        let db = db_helper::get_admin_db_connection().await?;
        let menus = SysMenu::find()
            .filter(SysMenuColumn::Id.is_in(menu_ids.to_vec()))
            .filter(SysMenuColumn::Status.eq(Status::Enabled))
            .order_by_asc(SysMenuColumn::Sequence)
            .into_model::<SysMenuModel>()
            .all(db)
            .await?;
        Ok(menus)
    }
}
