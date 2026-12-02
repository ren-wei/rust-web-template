//! 系统组织服务输入定义

use serde::{Deserialize, Serialize};
use server_core::web::page::PageRequest;

/// 组织分页查询请求
#[derive(Debug, Serialize, Deserialize)]
pub struct OrganizationPageRequest {
    #[serde(flatten)]
    pub page_details: PageRequest,
    pub keywords: Option<String>,
}
