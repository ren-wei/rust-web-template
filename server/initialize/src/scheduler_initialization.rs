use server_global::{project_error, project_info};

use crate::InitResult;

/// 启动服务内置定时调度器。
///
/// 调用前应确保数据库等基础设施已经初始化完成，因为调度任务会通过
/// service 层访问数据库。
pub async fn initialize_scheduler() -> InitResult {
    match server_scheduler::start_scheduler().await {
        Ok(()) => {
            project_info!("Scheduler initialized");
            Ok(())
        },
        Err(err) => {
            project_error!("Scheduler failed to start: {}", err);
            Err(err)
        },
    }
}
