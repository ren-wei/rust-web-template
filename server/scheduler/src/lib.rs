use std::sync::OnceLock;

mod jobs;
mod registry;
mod runner;

use server_global::project_warn;
use tokio_cron_scheduler::JobScheduler;

pub use runner::SchedulerError;

static SCHEDULER: OnceLock<JobScheduler> = OnceLock::new();

/// 注册并启动内置定时任务。
///
/// 注册过程在调用方线程上完成，失败会直接返回，避免调度器在后台静默失败；
/// 调度器句柄保存在进程级静态变量中，随进程存活。
pub async fn start_scheduler() -> Result<(), SchedulerError> {
    let scheduler = runner::start(registry::default_scheduled_jobs()).await?;
    if SCHEDULER.set(scheduler).is_err() {
        project_warn!("Scheduler already started, ignoring duplicate start");
    }
    Ok(())
}
