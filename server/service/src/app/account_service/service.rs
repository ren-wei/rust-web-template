use std::sync::Arc;

use chrono::{Duration, NaiveDateTime, Utc};
use server_global::{project_info, project_warn};
use tracing::instrument;

use super::{
    errors::AppAccountError,
    input::RequestAccountDeletionInput,
    output::{AccountDeletionRunSummary, AccountDeletionStatusOutput},
    ports::{AccountDeletionRepositoryPort, AccountPasswordPort, AccountTokenPort},
};

const FREEZE_DAYS: i64 = 7;
const DUE_USER_BATCH: u64 = 50;

#[async_trait::async_trait]
pub trait TAppAccountDeletionService: Send + Sync {
    async fn status(&self, user_id: i32) -> Result<AccountDeletionStatusOutput, AppAccountError>;

    async fn request(
        &self,
        user_id: i32,
        input: RequestAccountDeletionInput,
    ) -> Result<AccountDeletionStatusOutput, AppAccountError>;

    async fn cancel(&self, user_id: i32) -> Result<AccountDeletionStatusOutput, AppAccountError>;

    /// 定时任务入口：处理所有到期注销，幂等
    async fn process_due(
        &self,
        now: NaiveDateTime,
    ) -> Result<AccountDeletionRunSummary, AppAccountError>;
}

pub struct AppAccountDeletionService {
    repository: Arc<dyn AccountDeletionRepositoryPort>,
    password: Arc<dyn AccountPasswordPort>,
    tokens: Arc<dyn AccountTokenPort>,
}

impl AppAccountDeletionService {
    pub fn new(
        repository: Box<dyn AccountDeletionRepositoryPort>,
        password: Box<dyn AccountPasswordPort>,
        tokens: Box<dyn AccountTokenPort>,
    ) -> Self {
        Self {
            repository: Arc::from(repository),
            password: Arc::from(password),
            tokens: Arc::from(tokens),
        }
    }

    async fn load_user(
        &self,
        user_id: i32,
    ) -> Result<super::ports::AccountUserRecord, AppAccountError> {
        self.repository
            .find_user(user_id)
            .await?
            .ok_or(AppAccountError::UserNotFound)
    }

    async fn cleanup_one(
        &self,
        user_id: i32,
        now: NaiveDateTime,
        _summary: &mut AccountDeletionRunSummary,
    ) -> Result<bool, AppAccountError> {
        let Some(user) = self.repository.find_user(user_id).await? else {
            return Ok(true);
        };
        if user.completed_at.is_some() {
            return Ok(true);
        }

        let username = format!("已注销用户{}", user.id);
        let password_hash = self.password.hash_random_password()?;
        self.repository
            .anonymize_user(user_id, now, &username, &password_hash)
            .await?;
        Ok(true)
    }
}

#[async_trait::async_trait]
impl TAppAccountDeletionService for AppAccountDeletionService {
    #[instrument(skip(self))]
    async fn status(&self, user_id: i32) -> Result<AccountDeletionStatusOutput, AppAccountError> {
        Ok(self.load_user(user_id).await?.status())
    }

    #[instrument(skip_all, fields(user_id = %user_id))]
    async fn request(
        &self,
        user_id: i32,
        input: RequestAccountDeletionInput,
    ) -> Result<AccountDeletionStatusOutput, AppAccountError> {
        let user = self.load_user(user_id).await?;
        if user.completed_at.is_some() {
            return Err(AppAccountError::AlreadyDeleted);
        }

        if input.confirm_text.trim() != "注销账号" {
            return Err(AppAccountError::InvalidConfirmText);
        }
        if !self.password.verify(&input.password, &user.password)? {
            return Err(AppAccountError::WrongPassword);
        }

        let reason = input
            .reason
            .map(|value| value.trim().to_string())
            .filter(|value| !value.is_empty());
        if reason
            .as_ref()
            .is_some_and(|value| value.chars().count() > 255)
        {
            return Err(AppAccountError::InvalidReason);
        }

        // 已申请时重复请求按幂等处理；不再延长冻结期，也不再重复施放副作用。
        if user.effective_at.is_some() {
            return Ok(user.status());
        }

        // 先清登录态，再落冻结字段：令牌失效失败时不留下「已冻结但还能刷新」的中间态。
        self.tokens
            .revoke_all(user_id, &input.current_token)
            .await?;

        let now = Utc::now().naive_utc();
        let effective_at = now + Duration::days(FREEZE_DAYS);
        self.repository
            .request_deletion(user_id, now, effective_at, reason.as_deref())
            .await?;

        project_info!(
            "Account deletion request accepted: user_id={}, effective_at={}",
            user_id,
            effective_at
        );
        Ok(AccountDeletionStatusOutput::from_times(
            Some(now),
            Some(effective_at),
            None,
            None,
        ))
    }

    #[instrument(skip(self), fields(user_id = %user_id))]
    async fn cancel(&self, user_id: i32) -> Result<AccountDeletionStatusOutput, AppAccountError> {
        let user = self.load_user(user_id).await?;
        if user.completed_at.is_some() {
            return Err(AppAccountError::AlreadyDeleted);
        }
        if user.effective_at.is_none() {
            return Ok(user.status());
        }

        let now = Utc::now().naive_utc();
        self.repository.cancel_deletion(user_id, now).await?;
        project_info!("Account deletion revoked: user_id={}", user_id);
        Ok(AccountDeletionStatusOutput::from_times(
            user.requested_at,
            None,
            Some(now),
            None,
        ))
    }

    #[instrument(skip(self))]
    async fn process_due(
        &self,
        now: NaiveDateTime,
    ) -> Result<AccountDeletionRunSummary, AppAccountError> {
        let user_ids = self
            .repository
            .list_due_user_ids(now, DUE_USER_BATCH)
            .await?;
        let mut summary = AccountDeletionRunSummary {
            due_checked: user_ids.len(),
            ..Default::default()
        };

        for user_id in user_ids {
            match self.cleanup_one(user_id, now, &mut summary).await {
                Ok(true) => summary.users_deleted += 1,
                Ok(false) => summary.users_incomplete += 1,
                Err(err) => {
                    summary.users_failed += 1;
                    project_warn!(
                        "Due account deletion cleanup failed, retrying next round: user_id={}, err={}",
                        user_id,
                        err
                    );
                },
            }
        }

        project_info!(
            "Account deletion cleanup completed: due={}, deleted={}, incomplete={}, failed={}",
            summary.due_checked,
            summary.users_deleted,
            summary.users_incomplete,
            summary.users_failed
        );
        Ok(summary)
    }
}
