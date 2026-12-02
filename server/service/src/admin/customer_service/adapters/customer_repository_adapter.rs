//! 用户运营仓库适配器
//! 使用 SeaORM 查询 tb_user 等通用表

use async_trait::async_trait;
use chrono::Utc;
use sea_orm::{
    ActiveModelTrait, ActiveValue, ColumnTrait, Condition, EntityTrait, PaginatorTrait,
    QueryFilter, QueryOrder,
};
use server_core::web::page::PaginatedData;
use server_model::entities::sea_orm_active_enums::{Status, UserSource};
use server_model::entities::tb_user;

use crate::admin::customer_service::errors::CustomerError;
use crate::admin::customer_service::input::CustomerPageRequest;
use crate::admin::customer_service::ports::CustomerRepositoryPort;
use crate::db_helper;

/// 用户运营仓库适配器
#[derive(Clone)]
pub struct CustomerRepositoryAdapter;

impl CustomerRepositoryAdapter {
    /// 创建新的用户运营仓库适配器
    pub fn new() -> Self {
        Self
    }
}

#[async_trait]
impl CustomerRepositoryPort for CustomerRepositoryAdapter {
    async fn find_paginated_users(
        &self,
        params: &CustomerPageRequest,
    ) -> Result<PaginatedData<tb_user::Model>, CustomerError> {
        let db = db_helper::get_admin_db_connection().await?;
        let mut query = tb_user::Entity::find();
        // 后台创建的账号（source = 'admin'）在「系统用户」页面里看，这里只列注册用户
        query = query.filter(tb_user::Column::Source.ne(UserSource::Admin));

        if let Some(ref keywords) = params.keywords {
            let kw = keywords.trim();
            if !kw.is_empty() {
                query = query.filter(
                    Condition::any()
                        .add(tb_user::Column::Username.contains(kw))
                        .add(tb_user::Column::Email.contains(kw))
                        .add(tb_user::Column::PhoneNumber.contains(kw)),
                );
            }
        }
        if let Some(ref status) = params.status {
            query = query.filter(tb_user::Column::Status.eq(status.clone()));
        }

        let total = query.clone().count(db).await?;
        let records = query
            .order_by_desc(tb_user::Column::CreatedAt)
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

    async fn find_user_by_id(&self, user_id: i32) -> Result<Option<tb_user::Model>, CustomerError> {
        let db = db_helper::get_admin_db_connection().await?;
        Ok(tb_user::Entity::find_by_id(user_id).one(db).await?)
    }

    async fn update_status(
        &self,
        user_id: i32,
        status: Status,
    ) -> Result<Option<tb_user::Model>, CustomerError> {
        let db = db_helper::get_admin_db_connection().await?;
        let user = match tb_user::Entity::find_by_id(user_id).one(db).await? {
            Some(user) => user,
            None => return Ok(None),
        };

        let mut active: tb_user::ActiveModel = user.into();
        active.status = ActiveValue::Set(status);
        active.updated_at = ActiveValue::Set(Utc::now().naive_utc());
        let updated = active.update(db).await?;
        Ok(Some(updated))
    }
}

impl Default for CustomerRepositoryAdapter {
    fn default() -> Self {
        Self::new()
    }
}
