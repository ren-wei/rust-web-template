//! 账号注销到期清理任务
//!
//! 每 10 分钟处理一次已过冻结期的账号：匿名化用户并记录完成时间。
//! 服务层按用户幂等，失败的用户下一轮重试，提前写入 `deletion_completed_at` 视为成功。

use async_trait::async_trait;
use chrono::Utc;
use serde_json::json;
use server_service::app::{TAppAccountDeletionService, create_default_account_deletion_service};

use crate::runner::{ScheduledJob, SchedulerError, TaskOutcome};

const ACCOUNT_DELETION_JOB_LOCK_ID: i64 = 2026102701;

pub struct AccountDeletionJob;

#[async_trait]
impl ScheduledJob for AccountDeletionJob {
    fn name(&self) -> &'static str {
        "account_deletion"
    }

    fn cron(&self) -> &'static str {
        "0 */10 * * * *"
    }

    fn lock_id(&self) -> i64 {
        ACCOUNT_DELETION_JOB_LOCK_ID
    }

    async fn run(&self) -> Result<TaskOutcome, SchedulerError> {
        let service = create_default_account_deletion_service();
        let summary = service.process_due(Utc::now().naive_utc()).await?;
        Ok(TaskOutcome::from_metrics(json!({
            "due_checked": summary.due_checked,
            "users_deleted": summary.users_deleted,
            "users_incomplete": summary.users_incomplete,
            "users_failed": summary.users_failed,
        })))
    }
}
