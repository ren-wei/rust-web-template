use async_trait::async_trait;
use chrono::NaiveDateTime;

use super::{errors::AppAccountError, output::AccountDeletionStatusOutput};

#[derive(Debug, Clone)]
pub struct AccountUserRecord {
    pub id: i32,
    pub username: String,
    pub password: String,
    pub requested_at: Option<NaiveDateTime>,
    pub effective_at: Option<NaiveDateTime>,
    pub cancelled_at: Option<NaiveDateTime>,
    pub completed_at: Option<NaiveDateTime>,
}

impl AccountUserRecord {
    pub fn status(&self) -> AccountDeletionStatusOutput {
        AccountDeletionStatusOutput::from_times(
            self.requested_at,
            self.effective_at,
            self.cancelled_at,
            self.completed_at,
        )
    }
}

/// 账号注销的数据访问端口。
///
/// 新增业务资源（文件、订单等）时，在这里补一个幂等的清理方法，
/// 再由 `service.rs` 在冻结 / 到期清理两个阶段调用。
#[async_trait]
pub trait AccountDeletionRepositoryPort: Send + Sync {
    async fn find_user(&self, user_id: i32) -> Result<Option<AccountUserRecord>, AppAccountError>;

    async fn request_deletion(
        &self,
        user_id: i32,
        requested_at: NaiveDateTime,
        effective_at: NaiveDateTime,
        reason: Option<&str>,
    ) -> Result<(), AppAccountError>;

    async fn cancel_deletion(
        &self,
        user_id: i32,
        cancelled_at: NaiveDateTime,
    ) -> Result<(), AppAccountError>;

    async fn list_due_user_ids(
        &self,
        now: NaiveDateTime,
        limit: u64,
    ) -> Result<Vec<i32>, AppAccountError>;

    /// 匿名化收尾：置空个人信息、禁用账号并记录完成时间；已完成的重复调用应报错
    async fn anonymize_user(
        &self,
        user_id: i32,
        completed_at: NaiveDateTime,
        anonymous_username: &str,
        random_password_hash: &str,
    ) -> Result<(), AppAccountError>;
}

#[async_trait]
pub trait AccountPasswordPort: Send + Sync {
    fn verify(&self, password: &str, hash: &str) -> Result<bool, AppAccountError>;
    fn hash_random_password(&self) -> Result<String, AppAccountError>;
}

#[async_trait]
pub trait AccountTokenPort: Send + Sync {
    /// 删除该用户全部 refresh token，并拉黑当前 access token
    async fn revoke_all(
        &self,
        user_id: i32,
        current_access_token: &str,
    ) -> Result<(), AppAccountError>;
}
