//! 登录日志服务输入定义

use serde::{Deserialize, Serialize};
use server_core::web::page::PageRequest;

/// 登录日志筛选条件
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LoginLogFilter {
    /// 关键词：账号 / 域 / IP / 地址 / User-Agent
    pub keywords: Option<String>,
    /// 开始时间，`YYYY-MM-DD HH:MM:SS` 或 `YYYY-MM-DD`
    pub start_time: Option<String>,
    /// 结束时间，`YYYY-MM-DD HH:MM:SS` 或 `YYYY-MM-DD`
    pub end_time: Option<String>,
    /// 登录结果：success / failed
    pub result: Option<String>,
    /// 登录类型
    pub login_type: Option<String>,
}

/// 登录日志分页查询请求
#[derive(Debug, Serialize, Deserialize)]
pub struct LoginLogPageRequest {
    #[serde(flatten)]
    pub page_details: PageRequest,
    #[serde(flatten)]
    pub filter: LoginLogFilter,
}

/// 登录日志导出请求
#[derive(Debug, Serialize, Deserialize)]
pub struct LoginLogExportRequest {
    #[serde(flatten)]
    pub filter: LoginLogFilter,
    /// 最大导出行数，默认 10000
    pub limit: Option<u64>,
}
