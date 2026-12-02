//! 系统访问密钥服务输出定义

use chrono::NaiveDateTime;
use serde::Serialize;
use server_model::entities::{
    sea_orm_active_enums::Status, sys_access_key::Model as SysAccessKeyModel,
};
use utoipa::ToSchema;

/// 访问密钥输出
///
/// 字段与 `sys_access_key` 实体一致（便于直接作为接口响应），另附解析后的创建人名称。
#[derive(Clone, Debug, PartialEq, Serialize, ToSchema)]
pub struct SysAccessKeyOutput {
    /// 访问密钥ID
    pub id: i32,
    /// 所属域
    pub domain: String,
    /// 访问密钥 Key
    pub access_key_id: String,
    /// 访问密钥 Secret
    pub access_key_secret: String,
    /// 状态
    pub status: Status,
    /// 描述
    pub description: Option<String>,
    /// 创建时间
    pub created_at: NaiveDateTime,
    /// 创建人用户ID
    pub created_by: String,
    /// 创建人显示名称；`created_by` 存的是用户 ID，未登记（如系统写入）时为空
    pub created_by_name: Option<String>,
}

impl SysAccessKeyOutput {
    /// 回填创建人显示名称
    pub fn with_created_by_name(mut self, created_by_name: Option<String>) -> Self {
        self.created_by_name = created_by_name;
        self
    }
}

impl From<SysAccessKeyModel> for SysAccessKeyOutput {
    fn from(access_key: SysAccessKeyModel) -> Self {
        Self {
            id: access_key.id,
            domain: access_key.domain,
            access_key_id: access_key.access_key_id,
            access_key_secret: access_key.access_key_secret,
            status: access_key.status,
            description: access_key.description,
            created_at: access_key.created_at,
            created_by: access_key.created_by,
            created_by_name: None,
        }
    }
}
