//! 用户运营服务输入定义

use serde::{Deserialize, Serialize};
use server_core::web::page::PageRequest;
use server_model::entities::sea_orm_active_enums::Status;

/// 用户分页查询请求
#[derive(Debug, Serialize, Deserialize)]
pub struct CustomerPageRequest {
    #[serde(flatten)]
    pub page_details: PageRequest,
    /// 搜索关键词（用户名/邮箱/手机号）
    pub keywords: Option<String>,
    /// 状态筛选
    pub status: Option<Status>,
}
