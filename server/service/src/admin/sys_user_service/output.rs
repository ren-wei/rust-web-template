//! 系统用户服务输出定义

use serde::Serialize;
use server_model::entities::{
    sea_orm_active_enums::Status, sys_role::Model as SysRoleModel, sys_user::Model as SysUserModel,
};
use utoipa::ToSchema;

/// 用户绑定的角色
#[derive(Clone, Debug, PartialEq, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct UserRoleOutput {
    /// 角色ID
    pub id: i32,
    /// 角色编码
    pub code: String,
    /// 角色名称
    pub name: String,
}

impl From<SysRoleModel> for UserRoleOutput {
    fn from(role: SysRoleModel) -> Self {
        Self {
            id: role.id,
            code: role.code,
            name: role.name,
        }
    }
}

/// 用户输出（不含密码）
#[derive(Clone, Debug, PartialEq, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct UserWithoutPassword {
    pub id: String,
    pub domain: String,
    pub username: String,
    /// 预置账号标记（系统初始化写入，不允许删除）
    pub built_in: bool,
    pub nick_name: String,
    pub avatar: Option<String>,
    pub email: Option<String>,
    pub phone_number: Option<String>,
    pub status: Status,
    /// 已绑定的角色；登录时解析成 JWT 的 role 声明，改完需重新登录才会生效
    pub roles: Vec<UserRoleOutput>,
    /// 创建时间（时间戳，毫秒）
    pub created_at: u64,
    pub created_by: String,
    /// 创建人显示名称；`created_by` 存的是用户 ID，未登记（如系统写入）时为空
    pub created_by_name: Option<String>,
    /// 更新时间（时间戳，毫秒）
    pub updated_at: Option<u64>,
    pub updated_by: Option<String>,
}

impl UserWithoutPassword {
    /// 回填创建人显示名称
    pub fn with_created_by_name(mut self, created_by_name: Option<String>) -> Self {
        self.created_by_name = created_by_name;
        self
    }

    /// 回填已绑定的角色
    pub fn with_roles(mut self, roles: Vec<UserRoleOutput>) -> Self {
        self.roles = roles;
        self
    }
}

impl From<SysUserModel> for UserWithoutPassword {
    fn from(model: SysUserModel) -> Self {
        Self {
            id: model.id.to_string(),
            domain: model.domain,
            username: model.username,
            built_in: model.built_in,
            nick_name: model.nick_name,
            avatar: model.avatar,
            email: model.email,
            phone_number: model.phone_number,
            status: model.status,
            roles: Vec::new(),
            created_at: model.created_at.and_utc().timestamp_millis() as u64,
            created_by: model.created_by,
            created_by_name: None,
            updated_at: model
                .updated_at
                .map(|t| t.and_utc().timestamp_millis() as u64),
            updated_by: model.updated_by,
        }
    }
}
