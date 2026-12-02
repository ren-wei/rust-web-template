//! SeaORM 用户仓储适配器

use async_trait::async_trait;
use sea_orm::{ActiveModelTrait, ColumnTrait, EntityTrait, QueryFilter};
use server_global::project_error;
use server_model::entities::{
    prelude::TbUser,
    tb_user::{ActiveModel as TbUserActiveModel, Column as TbUserColumn, Model as TbUserModel},
};

use crate::{
    app::auth_service::{AppAuthError, ports::UserRepositoryPort},
    db_helper::{CurrentConfig, exec_with_current_config},
    helper::db_helper,
};

/// SeaORM 用户仓储适配器
#[derive(Clone)]
pub struct SeaOrmUserRepositoryAdapter;

impl SeaOrmUserRepositoryAdapter {
    pub fn new() -> Self {
        Self
    }

    pub fn get_user_id(&self, user: &TbUserActiveModel) -> Result<i32, AppAuthError> {
        let user_id = match &user.id {
            sea_orm::ActiveValue::Set(v) => *v,
            sea_orm::ActiveValue::Unchanged(v) => *v,
            sea_orm::ActiveValue::NotSet => {
                project_error!("User not found: {:?}", user);
                return Err(AppAuthError::UserNotFound);
            },
        };
        Ok(user_id)
    }
}

#[async_trait]
impl UserRepositoryPort for SeaOrmUserRepositoryAdapter {
    async fn find_by_id(&self, user_id: i32) -> Result<Option<TbUserModel>, AppAuthError> {
        let db = db_helper::get_customer_db_connection().await?;
        TbUser::find_by_id(user_id)
            .one(db)
            .await
            .map_err(AppAuthError::from)
    }

    async fn find_by_email(&self, email: &str) -> Result<Option<TbUserModel>, AppAuthError> {
        let db = db_helper::get_customer_db_connection().await?;
        TbUser::find()
            .filter(TbUserColumn::Email.eq(email))
            .one(db)
            .await
            .map_err(AppAuthError::from)
    }

    async fn find_by_phone(&self, phone: &str) -> Result<Option<TbUserModel>, AppAuthError> {
        let db = db_helper::get_customer_db_connection().await?;
        TbUser::find()
            .filter(TbUserColumn::PhoneNumber.eq(phone))
            .one(db)
            .await
            .map_err(AppAuthError::from)
    }

    async fn find_by_identifier(
        &self,
        identifier: &str,
    ) -> Result<Option<TbUserModel>, AppAuthError> {
        if identifier.contains('@') {
            self.find_by_email(identifier).await
        } else if identifier
            .strip_prefix('+')
            .unwrap_or(identifier)
            .chars()
            .all(|c| c.is_ascii_digit())
        {
            self.find_by_phone(identifier).await
        } else {
            Ok(None)
        }
    }

    async fn create_user(&self, user: TbUserActiveModel) -> Result<TbUserModel, AppAuthError> {
        let db = db_helper::get_customer_db_connection().await?;
        user.insert(db).await.map_err(AppAuthError::from)
    }

    #[tracing::instrument(skip(self))]
    async fn update_user(&self, user: TbUserActiveModel) -> Result<(), AppAuthError> {
        let db = db_helper::get_customer_db_connection().await?;
        exec_with_current_config(
            db,
            CurrentConfig::Customer {
                user_id: self.get_user_id(&user)?,
            },
            async |txn| {
                user.update(txn).await?;
                Ok(())
            },
        )
        .await?;
        Ok(())
    }

    async fn exists_by_email(&self, email: &str) -> Result<bool, AppAuthError> {
        let db = db_helper::get_customer_db_connection().await?;
        let exists = TbUser::find()
            .filter(TbUserColumn::Email.eq(email))
            .one(db)
            .await?
            .is_some();
        Ok(exists)
    }

    async fn exists_by_phone(&self, phone: &str) -> Result<bool, AppAuthError> {
        let db = db_helper::get_customer_db_connection().await?;
        let exists = TbUser::find()
            .filter(TbUserColumn::PhoneNumber.eq(phone))
            .one(db)
            .await?
            .is_some();
        Ok(exists)
    }
}

impl Default for SeaOrmUserRepositoryAdapter {
    fn default() -> Self {
        Self::new()
    }
}
