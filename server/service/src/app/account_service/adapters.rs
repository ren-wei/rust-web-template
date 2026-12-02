use async_trait::async_trait;
use chrono::NaiveDateTime;
use redis::AsyncCommands;
use sea_orm::{ColumnTrait, EntityTrait, QueryFilter, QueryOrder, QuerySelect, Set};
use server_config::JwtConfig;
use server_core::web::jwt::token_blacklist_key;
use server_global::global;
use server_model::entities::sea_orm_active_enums::Status;
use server_model::entities::{prelude::TbUser, tb_user};
use server_utils::SecureUtil;

use crate::helper::{db_helper, redis_helper};

use super::{
    errors::AppAccountError,
    ports::{
        AccountDeletionRepositoryPort, AccountPasswordPort, AccountTokenPort, AccountUserRecord,
    },
};

#[derive(Clone, Default)]
pub struct SeaOrmAccountDeletionRepositoryAdapter;

impl SeaOrmAccountDeletionRepositoryAdapter {
    pub fn new() -> Self {
        Self
    }
}

#[async_trait]
impl AccountDeletionRepositoryPort for SeaOrmAccountDeletionRepositoryAdapter {
    async fn find_user(&self, user_id: i32) -> Result<Option<AccountUserRecord>, AppAccountError> {
        let db = db_helper::get_admin_db_connection().await?;
        let user = TbUser::find_by_id(user_id).one(db).await?;
        Ok(user.map(|user| AccountUserRecord {
            id: user.id,
            username: user.username,
            password: user.password,
            requested_at: user.deletion_requested_at,
            effective_at: user.deletion_effective_at,
            cancelled_at: user.deletion_cancelled_at,
            completed_at: user.deletion_completed_at,
        }))
    }

    async fn request_deletion(
        &self,
        user_id: i32,
        requested_at: NaiveDateTime,
        effective_at: NaiveDateTime,
        reason: Option<&str>,
    ) -> Result<(), AppAccountError> {
        let db = db_helper::get_admin_db_connection().await?;
        tb_user::Entity::update_many()
            .filter(tb_user::Column::Id.eq(user_id))
            .set(tb_user::ActiveModel {
                deletion_requested_at: Set(Some(requested_at)),
                deletion_effective_at: Set(Some(effective_at)),
                deletion_cancelled_at: Set(None),
                deletion_reason: Set(reason.map(ToString::to_string)),
                updated_at: Set(requested_at),
                ..Default::default()
            })
            .exec(db)
            .await?;
        Ok(())
    }

    async fn cancel_deletion(
        &self,
        user_id: i32,
        cancelled_at: NaiveDateTime,
    ) -> Result<(), AppAccountError> {
        let db = db_helper::get_admin_db_connection().await?;
        tb_user::Entity::update_many()
            .filter(tb_user::Column::Id.eq(user_id))
            .filter(tb_user::Column::DeletionCompletedAt.is_null())
            .set(tb_user::ActiveModel {
                deletion_effective_at: Set(None),
                deletion_cancelled_at: Set(Some(cancelled_at)),
                updated_at: Set(cancelled_at),
                ..Default::default()
            })
            .exec(db)
            .await?;
        Ok(())
    }

    async fn list_due_user_ids(
        &self,
        now: NaiveDateTime,
        limit: u64,
    ) -> Result<Vec<i32>, AppAccountError> {
        let db = db_helper::get_admin_db_connection().await?;
        let users = TbUser::find()
            .filter(tb_user::Column::DeletionEffectiveAt.lte(now))
            .filter(tb_user::Column::DeletionCompletedAt.is_null())
            .order_by_asc(tb_user::Column::DeletionEffectiveAt)
            .limit(limit)
            .all(db)
            .await?;
        Ok(users.into_iter().map(|user| user.id).collect())
    }

    async fn anonymize_user(
        &self,
        user_id: i32,
        completed_at: NaiveDateTime,
        anonymous_username: &str,
        random_password_hash: &str,
    ) -> Result<(), AppAccountError> {
        let db = db_helper::get_admin_db_connection().await?;
        let result = tb_user::Entity::update_many()
            .filter(tb_user::Column::Id.eq(user_id))
            .filter(tb_user::Column::DeletionCompletedAt.is_null())
            .set(tb_user::ActiveModel {
                username: Set(anonymous_username.to_string()),
                password: Set(random_password_hash.to_string()),
                avatar: Set(None),
                email: Set(None),
                phone_number: Set(None),
                open_id: Set(None),
                status: Set(Status::Disabled),
                deletion_completed_at: Set(Some(completed_at)),
                updated_at: Set(completed_at),
                ..Default::default()
            })
            .exec(db)
            .await?;
        if result.rows_affected == 0 {
            return Err(AppAccountError::AlreadyDeleted);
        }
        Ok(())
    }
}

#[derive(Debug, Default, Clone, Copy)]
pub struct SecureAccountPasswordAdapter;

impl SecureAccountPasswordAdapter {
    pub fn new() -> Self {
        Self
    }
}

#[async_trait]
impl AccountPasswordPort for SecureAccountPasswordAdapter {
    fn verify(&self, password: &str, hash: &str) -> Result<bool, AppAccountError> {
        SecureUtil::verify_password(password.as_bytes(), hash)
            .map_err(|_| AppAccountError::PasswordHashError)
    }

    fn hash_random_password(&self) -> Result<String, AppAccountError> {
        let random = format!("{}{}", UlidSeed::generate(), UlidSeed::generate());
        SecureUtil::hash_password(random.as_bytes()).map_err(|_| AppAccountError::PasswordHashError)
    }
}

struct UlidSeed;

impl UlidSeed {
    fn generate() -> String {
        ulid::Ulid::new().to_string()
    }
}

#[derive(Debug, Default, Clone, Copy)]
pub struct RedisAccountTokenAdapter;

impl RedisAccountTokenAdapter {
    pub fn new() -> Self {
        Self
    }
}

#[async_trait]
impl AccountTokenPort for RedisAccountTokenAdapter {
    async fn revoke_all(
        &self,
        user_id: i32,
        current_access_token: &str,
    ) -> Result<(), AppAccountError> {
        let jwt = global::get_config::<JwtConfig>()
            .await
            .ok_or(AppAccountError::ConfigError)?;
        let mut conn = redis_helper::get_redis_connection()
            .await
            .map_err(|_| AppAccountError::TokenRevocationError)?;

        let user_key = format!("user_refresh_tokens:{}", user_id);
        let refresh_tokens: Vec<String> = conn
            .smembers(&user_key)
            .await
            .map_err(|_| AppAccountError::TokenRevocationError)?;
        for refresh_token in refresh_tokens {
            let key = format!("refresh_token:{}", refresh_token);
            let _: Result<(), _> = conn.del(&key).await;
        }
        let _: Result<(), _> = conn.del::<_, ()>(&user_key).await;

        let blacklist_key = token_blacklist_key(current_access_token);
        conn.set_ex::<_, _, ()>(&blacklist_key, "1", jwt.expire as u64)
            .await
            .map_err(|_| AppAccountError::TokenRevocationError)?;

        Ok(())
    }
}
