//! 系统用户仓库适配器
//! 使用 SeaORM 实现系统用户的数据库操作

use async_trait::async_trait;
use chrono::Local;
use sea_orm::{
    ActiveModelTrait, ColumnTrait, Condition, ConnectionTrait, EntityTrait, IntoActiveModel,
    PaginatorTrait, QueryFilter, QuerySelect, Set, TransactionTrait,
};
use server_core::web::page::PaginatedData;
use server_global::project_error;
use server_model::entities::{
    prelude::{SysRole, SysUser, SysUserRole},
    sys_role::{Column as SysRoleColumn, Model as SysRoleModel},
    sys_user::{ActiveModel as SysUserActiveModel, Column as SysUserColumn, Model as SysUserModel},
    sys_user_role::{ActiveModel as SysUserRoleActiveModel, Column as SysUserRoleColumn},
};
use server_utils::SecureUtil;
use std::collections::HashMap;

use crate::admin::sys_user_service::input::{
    CreateSysUserInput, SysUserPageRequest, UpdateSysUserInput,
};
use crate::{
    admin::sys_user_service::{errors::UserError, ports::SysUserRepositoryPort},
    db_helper,
};

/// 系统用户仓库适配器
#[derive(Clone)]
pub struct SysUserRepositoryAdapter;

impl SysUserRepositoryAdapter {
    /// 创建新的系统用户仓库适配器
    pub fn new() -> Self {
        Self
    }

    /// 创建与更新都必须写入 Argon2 哈希：明文入库会让登录时
    /// `SecureUtil::verify_password` 解析哈希失败，表现为改完密码就登录不上
    fn hash_password(raw: &str) -> Result<String, UserError> {
        SecureUtil::hash_password(raw.as_bytes()).map_err(|e| {
            project_error!("Password hashing failed: {}", e);
            UserError::PasswordHashFailed
        })
    }

    /// 写入用户角色关联；调用方需保证 `role_ids` 已去重且都存在
    async fn insert_user_roles<C: ConnectionTrait>(
        db: &C,
        user_id: i32,
        role_ids: &[i32],
    ) -> Result<(), UserError> {
        let relations = role_ids.iter().map(|role_id| SysUserRoleActiveModel {
            user_id: Set(user_id),
            role_id: Set(*role_id),
        });
        SysUserRole::insert_many(relations).exec(db).await?;
        Ok(())
    }
}

impl Default for SysUserRepositoryAdapter {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl SysUserRepositoryPort for SysUserRepositoryAdapter {
    async fn find_all(&self) -> Result<Vec<SysUserModel>, UserError> {
        let db = db_helper::get_admin_db_connection().await?;
        Ok(SysUser::find().all(db).await?)
    }

    async fn find_paginated(
        &self,
        params: SysUserPageRequest,
    ) -> Result<PaginatedData<SysUserModel>, UserError> {
        let db = db_helper::get_admin_db_connection().await?;
        let mut query = SysUser::find();

        if let Some(ref keywords) = params.keywords {
            query = query.filter(Condition::any().add(SysUserColumn::Username.contains(keywords)));
        }

        let total = query.clone().count(db).await?;
        let records = query
            .paginate(db, params.page_details.size)
            .fetch_page(params.page_details.current - 1)
            .await?;

        Ok(PaginatedData {
            current: params.page_details.current,
            size: params.page_details.size,
            total,
            records,
        })
    }

    async fn exists_by_username(&self, username: &str) -> Result<bool, UserError> {
        let db = db_helper::get_admin_db_connection().await?;
        Ok(SysUser::find()
            .filter(SysUserColumn::Username.eq(username))
            .one(db)
            .await?
            .is_some())
    }

    async fn find_by_id(&self, id: i32) -> Result<Option<SysUserModel>, UserError> {
        let db = db_helper::get_admin_db_connection().await?;
        Ok(SysUser::find_by_id(id).one(db).await?)
    }

    async fn create(
        &self,
        input: CreateSysUserInput,
        operator_id: &str,
    ) -> Result<SysUserModel, UserError> {
        let password = Self::hash_password(&input.password)?;
        let role_ids = input.role_ids.clone().unwrap_or_default();
        let db = db_helper::get_admin_db_connection().await?;
        let txn = db.begin().await?;

        let user = SysUserActiveModel {
            domain: Set(input.domain),
            username: Set(input.username),
            password: Set(password),
            built_in: Set(false),
            nick_name: Set(input.nick_name),
            avatar: Set(input.avatar),
            email: Set(input.email),
            phone_number: Set(input.phone_number),
            status: Set(input.status),
            created_at: Set(Local::now().naive_local()),
            created_by: Set(operator_id.to_string()),
            ..Default::default()
        }
        .insert(&txn)
        .await?;

        if !role_ids.is_empty() {
            Self::insert_user_roles(&txn, user.id, &role_ids).await?;
        }

        txn.commit().await?;
        Ok(user)
    }

    async fn update(&self, id: i32, input: UpdateSysUserInput) -> Result<SysUserModel, UserError> {
        let password = Self::hash_password(&input.user.password)?;
        let role_ids = input.user.role_ids.clone();
        let db = db_helper::get_admin_db_connection().await?;
        let txn = db.begin().await?;

        let mut user: SysUserActiveModel = SysUser::find_by_id(id)
            .one(&txn)
            .await?
            .ok_or(UserError::UserNotFound)?
            .into_active_model();

        user.domain = Set(input.user.domain);
        user.username = Set(input.user.username);
        user.password = Set(password);
        user.nick_name = Set(input.user.nick_name);
        user.avatar = Set(input.user.avatar);
        user.email = Set(input.user.email);
        user.phone_number = Set(input.user.phone_number);
        user.status = Set(input.user.status);

        let updated_user = user.update(&txn).await?;

        // `None` 表示本次不调整角色，`Some` 才覆盖（空数组即清空）
        if let Some(role_ids) = role_ids {
            SysUserRole::delete_many()
                .filter(SysUserRoleColumn::UserId.eq(id))
                .exec(&txn)
                .await?;

            if !role_ids.is_empty() {
                Self::insert_user_roles(&txn, id, &role_ids).await?;
            }
        }

        txn.commit().await?;
        Ok(updated_user)
    }

    async fn delete(&self, id: i32) -> Result<bool, UserError> {
        let db = db_helper::get_admin_db_connection().await?;
        let txn = db.begin().await?;

        // sys_user_role 对 sys_user 有外键，先清理角色关联再删账号
        SysUserRole::delete_many()
            .filter(SysUserRoleColumn::UserId.eq(id))
            .exec(&txn)
            .await?;

        let result = SysUser::delete_by_id(id).exec(&txn).await?;
        txn.commit().await?;

        Ok(result.rows_affected > 0)
    }

    async fn find_roles_by_user_ids(
        &self,
        user_ids: &[i32],
    ) -> Result<HashMap<i32, Vec<SysRoleModel>>, UserError> {
        if user_ids.is_empty() {
            return Ok(HashMap::new());
        }

        let db = db_helper::get_admin_db_connection().await?;
        let relations: Vec<(i32, i32)> = SysUserRole::find()
            .select_only()
            .column(SysUserRoleColumn::UserId)
            .column(SysUserRoleColumn::RoleId)
            .filter(SysUserRoleColumn::UserId.is_in(user_ids.to_vec()))
            .into_tuple::<(i32, i32)>()
            .all(db)
            .await?;

        if relations.is_empty() {
            return Ok(HashMap::new());
        }

        let role_ids: Vec<i32> = relations.iter().map(|(_, role_id)| *role_id).collect();
        let roles_by_id: HashMap<i32, SysRoleModel> = self
            .find_roles_by_ids(&role_ids)
            .await?
            .into_iter()
            .map(|role| (role.id, role))
            .collect();

        let mut roles_by_user: HashMap<i32, Vec<SysRoleModel>> = HashMap::new();
        for (user_id, role_id) in relations {
            if let Some(role) = roles_by_id.get(&role_id) {
                roles_by_user.entry(user_id).or_default().push(role.clone());
            }
        }
        for roles in roles_by_user.values_mut() {
            roles.sort_by_key(|role| role.id);
        }

        Ok(roles_by_user)
    }

    async fn find_roles_by_ids(&self, role_ids: &[i32]) -> Result<Vec<SysRoleModel>, UserError> {
        if role_ids.is_empty() {
            return Ok(vec![]);
        }

        let db = db_helper::get_admin_db_connection().await?;
        Ok(SysRole::find()
            .filter(SysRoleColumn::Id.is_in(role_ids.to_vec()))
            .all(db)
            .await?)
    }
}
