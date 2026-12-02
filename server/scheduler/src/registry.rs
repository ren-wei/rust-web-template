use std::sync::Arc;

use crate::jobs::AccountDeletionJob;
use crate::runner::ScheduledJob;

/// 内置定时任务注册表。
///
/// 新增任务：在 `jobs/` 实现 [`ScheduledJob`]，在这里追加一行即可；
/// 执行记录、分布式锁与后台「定时任务」页自动生效。
pub fn default_scheduled_jobs() -> Vec<Arc<dyn ScheduledJob>> {
    vec![Arc::new(AccountDeletionJob)]
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::default_scheduled_jobs;

    #[test]
    fn default_jobs_have_unique_names_and_lock_ids() {
        let jobs = default_scheduled_jobs();
        let mut names = HashSet::new();
        let mut lock_ids = HashSet::new();

        for job in &jobs {
            assert!(
                names.insert(job.name()),
                "duplicate job name: {}",
                job.name()
            );
            assert!(
                lock_ids.insert(job.lock_id()),
                "duplicate lock id: {}",
                job.lock_id()
            );
        }
    }
}
