//! 系统角色服务输入定义

use serde::{Deserialize, Serialize};
use server_core::web::page::PageRequest;
use server_model::entities::sea_orm_active_enums::Status;
use utoipa::ToSchema;
use validator::Validate;

/// 角色分页查询请求
#[derive(Debug, Serialize, Deserialize)]
pub struct RolePageRequest {
    #[serde(flatten)]
    pub page_details: PageRequest,
    pub keywords: Option<String>,
}

/// 角色输入
#[derive(Deserialize, Validate, ToSchema)]
pub struct RoleInput {
    /// 父角色ID
    pub pid: String,
    /// 角色编码
    #[validate(length(
        min = 1,
        max = 50,
        message = "角色编码不能为空，且长度不能超过 50 个字符"
    ))]
    pub code: String,
    /// 角色名称
    #[validate(length(
        min = 1,
        max = 50,
        message = "角色名称不能为空，且长度不能超过 50 个字符"
    ))]
    pub name: String,
    /// 状态
    pub status: Status,
    /// 描述
    #[validate(length(max = 200, message = "描述不能超过 200 个字符"))]
    pub description: Option<String>,
}

/// 创建角色输入
pub type CreateRoleInput = RoleInput;

/// 更新角色输入
#[derive(Deserialize, Validate, ToSchema)]
pub struct UpdateRoleInput {
    /// 角色ID
    pub id: String,
    #[serde(flatten)]
    #[schema(inline)]
    pub role: RoleInput,
}
