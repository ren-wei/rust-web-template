//! 系统端点服务输入定义

use serde::{Deserialize, Serialize};
use server_core::web::page::PageRequest;

/// 端点分页查询请求
#[derive(Debug, Serialize, Deserialize)]
pub struct EndpointPageRequest {
    #[serde(flatten)]
    pub page_details: PageRequest,
    pub keywords: Option<String>,
}
