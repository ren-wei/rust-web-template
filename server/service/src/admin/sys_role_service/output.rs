//! 系统角色服务输出定义

use chrono::NaiveDateTime;
use serde::Serialize;
use server_model::entities::{sea_orm_active_enums::Status, sys_role::Model as SysRoleModel};
use utoipa::ToSchema;

/// 角色输出
///
/// 字段与 `sys_role` 实体一致（便于直接作为接口响应），另附解析后的创建人名称。
#[derive(Clone, Debug, PartialEq, Serialize, ToSchema)]
pub struct RoleOutput {
    /// 角色ID
    pub id: i32,
    /// 角色编码
    pub code: String,
    /// 角色名称
    pub name: String,
    /// 描述
    pub description: Option<String>,
    /// 父角色ID
    pub pid: String,
    /// 状态
    pub status: Status,
    /// 创建时间
    pub created_at: NaiveDateTime,
    /// 创建人用户ID
    pub created_by: String,
    /// 创建人显示名称；`created_by` 存的是用户 ID，未登记（如系统写入）时为空
    pub created_by_name: Option<String>,
    /// 更新时间
    pub updated_at: Option<NaiveDateTime>,
    /// 更新人用户ID
    pub updated_by: Option<String>,
}

impl RoleOutput {
    /// 回填创建人显示名称
    pub fn with_created_by_name(mut self, created_by_name: Option<String>) -> Self {
        self.created_by_name = created_by_name;
        self
    }
}

impl From<SysRoleModel> for RoleOutput {
    fn from(role: SysRoleModel) -> Self {
        Self {
            id: role.id,
            code: role.code,
            name: role.name,
            description: role.description,
            pid: role.pid,
            status: role.status,
            created_at: role.created_at,
            created_by: role.created_by,
            created_by_name: None,
            updated_at: role.updated_at,
            updated_by: role.updated_by,
        }
    }
}
