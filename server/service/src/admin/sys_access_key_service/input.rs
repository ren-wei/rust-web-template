//! 系统访问密钥服务输入定义

use serde::{Deserialize, Serialize};
use server_core::web::page::PageRequest;
use server_model::entities::sea_orm_active_enums::Status;
use utoipa::ToSchema;
use validator::Validate;

/// 访问密钥分页查询请求
#[derive(Debug, Serialize, Deserialize)]
pub struct AccessKeyPageRequest {
    #[serde(flatten)]
    pub page_details: PageRequest,
    pub keywords: Option<String>,
}

/// 访问密钥输入
#[derive(Deserialize, Validate, ToSchema)]
pub struct AccessKeyInput {
    /// 所属域
    pub domain: String,
    /// 状态
    pub status: Status,
    /// 描述
    #[validate(length(max = 200, message = "描述不能超过 200 个字符"))]
    pub description: Option<String>,
}

/// 创建访问密钥输入
pub type CreateAccessKeyInput = AccessKeyInput;
