//! 系统授权服务输入定义

use serde::{Deserialize, Serialize};
use validator::Validate;

/// 分配权限输入
#[derive(Debug, Deserialize, Serialize, Validate)]
#[serde(rename_all = "camelCase")]
pub struct AssignPermissionDto {
    #[validate(length(min = 1, message = "域编码不能为空"))]
    pub domain: String,

    #[validate(length(min = 1, message = "角色 ID 不能为空"))]
    pub role_id: String,

    #[validate(length(min = 1, message = "权限列表不能为空"))]
    pub permissions: Vec<String>,
}

/// 分配路由输入
#[derive(Debug, Deserialize, Serialize, Validate)]
#[serde(rename_all = "camelCase")]
pub struct AssignRouteDto {
    #[validate(length(min = 1, message = "域编码不能为空"))]
    pub domain: String,

    #[validate(length(min = 1, message = "角色 ID 不能为空"))]
    pub role_id: String,

    #[validate(length(min = 1, message = "路由列表不能为空"))]
    pub route_ids: Vec<i32>,
}

/// 分配用户输入
#[derive(Debug, Deserialize, Serialize, Validate)]
#[serde(rename_all = "camelCase")]
pub struct AssignUserDto {
    #[validate(length(min = 1, message = "角色 ID 不能为空"))]
    pub role_id: String,

    #[validate(length(min = 1, message = "用户列表不能为空"))]
    pub user_ids: Vec<String>,
}
