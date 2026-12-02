//! 系统角色仓库适配器
//! 使用 SeaORM 实现系统角色的数据库操作

use async_trait::async_trait;
use chrono::Local;
use sea_orm::{
    ActiveModelTrait, ColumnTrait, Condition, EntityTrait, PaginatorTrait, QueryFilter, Set,
};
use server_core::web::page::PaginatedData;
use server_model::entities::{
    prelude::SysRole,
    sys_role::{ActiveModel as SysRoleActiveModel, Column as SysRoleColumn, Model as SysRoleModel},
};

use crate::admin::sys_role_service::input::{CreateRoleInput, RolePageRequest, UpdateRoleInput};
use crate::{
    admin::sys_role_service::{errors::RoleError, ports::SysRoleRepositoryPort},
    db_helper,
};

/// 系统角色仓库适配器
#[derive(Clone)]
pub struct SysRoleRepositoryAdapter;

impl SysRoleRepositoryAdapter {
    /// 创建新的系统角色仓库适配器
    pub fn new() -> Self {
        Self
    }
}

impl Default for SysRoleRepositoryAdapter {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl SysRoleRepositoryPort for SysRoleRepositoryAdapter {
    async fn find_paginated(
        &self,
        params: RolePageRequest,
    ) -> Result<PaginatedData<SysRoleModel>, RoleError> {
        let db = db_helper::get_admin_db_connection().await?;
        let mut query = SysRole::find();

        if let Some(ref keywords) = params.keywords {
            query = query.filter(Condition::any().add(SysRoleColumn::Name.contains(keywords)));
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

    async fn exists_by_code(&self, code: &str, exclude_id: Option<i32>) -> Result<bool, RoleError> {
        let db = db_helper::get_admin_db_connection().await?;
        let mut query = SysRole::find().filter(SysRoleColumn::Code.eq(code));

        if let Some(id) = exclude_id {
            query = query.filter(SysRoleColumn::Id.ne(id));
        }

        Ok(query.one(db).await?.is_some())
    }

    async fn find_by_id(&self, id: i32) -> Result<Option<SysRoleModel>, RoleError> {
        let db = db_helper::get_admin_db_connection().await?;
        Ok(SysRole::find_by_id(id).one(db).await?)
    }

    async fn create(
        &self,
        input: CreateRoleInput,
        operator_id: &str,
    ) -> Result<SysRoleModel, RoleError> {
        let db = db_helper::get_admin_db_connection().await?;
        let role = SysRoleActiveModel {
            pid: Set(input.pid),
            code: Set(input.code),
            name: Set(input.name),
            status: Set(input.status),
            description: Set(input.description),
            created_at: Set(Local::now().naive_local()),
            created_by: Set(operator_id.to_string()),
            ..Default::default()
        };

        Ok(role.insert(db).await?)
    }

    async fn update(&self, id: i32, input: UpdateRoleInput) -> Result<SysRoleModel, RoleError> {
        let db = db_helper::get_admin_db_connection().await?;
        let role: SysRoleActiveModel = SysRole::find_by_id(id)
            .one(db)
            .await?
            .ok_or(RoleError::RoleNotFound)?
            .into();

        let role = SysRoleActiveModel {
            id: Set(id),
            pid: Set(input.role.pid),
            code: Set(input.role.code),
            name: Set(input.role.name),
            description: Set(input.role.description),
            updated_at: Set(Some(Local::now().naive_local())),
            ..role
        };

        Ok(role.update(db).await?)
    }

    async fn delete(&self, id: i32) -> Result<(), RoleError> {
        let db = db_helper::get_admin_db_connection().await?;
        SysRole::delete_by_id(id).exec(db).await?;
        Ok(())
    }
}
