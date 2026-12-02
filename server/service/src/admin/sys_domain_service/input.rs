//! 系统域服务输入定义

use serde::{Deserialize, Serialize};
use server_core::web::page::PageRequest;
use utoipa::ToSchema;
use validator::Validate;

/// 域分页查询请求
#[derive(Debug, Serialize, Deserialize)]
pub struct DomainPageRequest {
    #[serde(flatten)]
    pub page_details: PageRequest,
    pub keywords: Option<String>,
}

/// 域输入
#[derive(Deserialize, Validate, ToSchema)]
pub struct DomainInput {
    /// 域编码
    #[validate(length(
        min = 1,
        max = 50,
        message = "域编码不能为空，且长度不能超过 50 个字符"
    ))]
    pub code: String,
    /// 域名称
    #[validate(length(
        min = 1,
        max = 100,
        message = "域名称不能为空，且长度不能超过 100 个字符"
    ))]
    pub name: String,
    /// 描述
    #[validate(length(max = 500, message = "描述不能超过 500 个字符"))]
    pub description: Option<String>,
}

/// 创建域输入
pub type CreateDomainInput = DomainInput;

/// 更新域输入
#[derive(Deserialize, Validate, ToSchema)]
pub struct UpdateDomainInput {
    /// 域ID
    pub id: String,
    #[serde(flatten)]
    #[schema(inline)]
    pub domain: DomainInput,
}
