//! 系统域服务输出定义

use chrono::NaiveDateTime;
use sea_orm::FromQueryResult;
use serde::Serialize;
use server_model::entities::{sea_orm_active_enums::Status, sys_domain::Model as SysDomainModel};
use utoipa::ToSchema;

/// 域输出
#[derive(Debug, FromQueryResult)]
pub struct DomainOutput {
    pub id: String,
    pub code: String,
    pub name: String,
    pub description: Option<String>,
}

/// 域输出
///
/// 字段与 `sys_domain` 实体一致（便于直接作为接口响应），另附解析后的创建人名称。
#[derive(Clone, Debug, PartialEq, Serialize, ToSchema)]
pub struct SysDomainOutput {
    /// 域ID
    pub id: i32,
    /// 域编码
    pub code: String,
    /// 域名称
    pub name: String,
    /// 描述
    pub description: Option<String>,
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

impl SysDomainOutput {
    /// 回填创建人显示名称
    pub fn with_created_by_name(mut self, created_by_name: Option<String>) -> Self {
        self.created_by_name = created_by_name;
        self
    }
}

impl From<SysDomainModel> for SysDomainOutput {
    fn from(domain: SysDomainModel) -> Self {
        Self {
            id: domain.id,
            code: domain.code,
            name: domain.name,
            description: domain.description,
            status: domain.status,
            created_at: domain.created_at,
            created_by: domain.created_by,
            created_by_name: None,
            updated_at: domain.updated_at,
            updated_by: domain.updated_by,
        }
    }
}
