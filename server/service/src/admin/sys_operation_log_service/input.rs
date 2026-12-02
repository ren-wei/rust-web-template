//! 系统操作日志服务输入定义

use serde::{Deserialize, Serialize};
use server_core::web::page::PageRequest;

/// 操作日志筛选条件
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OperationLogFilter {
    /// 关键词：操作人 / 域 / IP / User-Agent / 模块 / 描述 / URL
    pub keywords: Option<String>,
    /// 开始时间，`YYYY-MM-DD HH:MM:SS` 或 `YYYY-MM-DD`
    pub start_time: Option<String>,
    /// 结束时间，`YYYY-MM-DD HH:MM:SS` 或 `YYYY-MM-DD`
    pub end_time: Option<String>,
    /// 操作人
    pub username: Option<String>,
    /// 请求方法：POST / PUT / PATCH / DELETE
    pub method: Option<String>,
}

/// 操作日志分页查询请求
#[derive(Debug, Serialize, Deserialize)]
pub struct OperationLogPageRequest {
    #[serde(flatten)]
    pub page_details: PageRequest,
    #[serde(flatten)]
    pub filter: OperationLogFilter,
}

/// 操作日志导出请求
#[derive(Debug, Serialize, Deserialize)]
pub struct OperationLogExportRequest {
    #[serde(flatten)]
    pub filter: OperationLogFilter,
    /// 最大导出行数，默认 10000
    pub limit: Option<u64>,
}
