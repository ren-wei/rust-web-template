//! 定时任务执行记录查询输入。

use serde::{Deserialize, Serialize};
use server_core::web::page::PageRequest;

/// 定时任务执行记录筛选条件。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScheduledTaskRecordFilter {
    /// 任务名称，支持模糊匹配。
    pub task_name: Option<String>,
    /// 执行结果：success / failed。
    pub status: Option<String>,
}

/// 定时任务执行记录分页请求。
#[derive(Debug, Serialize, Deserialize)]
pub struct ScheduledTaskRecordPageRequest {
    pub page_details: PageRequest,
    pub filter: ScheduledTaskRecordFilter,
}
