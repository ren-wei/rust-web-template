//! 系统用户服务输入定义

use serde::{Deserialize, Serialize};
use server_core::web::page::PageRequest;
use server_model::entities::sea_orm_active_enums::Status;
use utoipa::ToSchema;
use validator::Validate;

/// 用户分页查询请求
#[derive(Debug, Serialize, Deserialize)]
pub struct SysUserPageRequest {
    #[serde(flatten)]
    pub page_details: PageRequest,
    pub keywords: Option<String>,
}

/// 用户输入
#[derive(Deserialize, Validate, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct SysUserInput {
    /// 所属域
    pub domain: String,
    /// 用户名
    #[validate(length(
        min = 1,
        max = 50,
        message = "用户名不能为空，且长度不能超过 50 个字符"
    ))]
    pub username: String,
    /// 密码
    #[validate(length(
        min = 6,
        max = 100,
        message = "密码不能为空，且长度需在 6~100 个字符之间"
    ))]
    pub password: String,
    /// 昵称
    #[validate(length(min = 1, max = 50, message = "昵称不能为空，且长度不能超过 50 个字符"))]
    pub nick_name: String,
    /// 头像
    pub avatar: Option<String>,
    /// 邮箱
    #[validate(email(message = "邮箱格式不正确"))]
    pub email: Option<String>,
    /// 手机号
    #[validate(length(max = 20, message = "手机号不能超过 20 个字符"))]
    pub phone_number: Option<String>,
    /// 状态
    pub status: Status,
    /// 角色 ID 列表
    ///
    /// 创建时缺省表示不分配角色；更新时缺省（`None`）表示保持原有角色，
    /// 传空数组表示清空角色。
    pub role_ids: Option<Vec<i32>>,
}

/// 创建用户输入
pub type CreateSysUserInput = SysUserInput;

/// 更新用户输入
#[derive(Deserialize, Validate, ToSchema)]
pub struct UpdateSysUserInput {
    /// 用户ID
    pub id: String,
    #[serde(flatten)]
    #[schema(inline)]
    pub user: SysUserInput,
}
