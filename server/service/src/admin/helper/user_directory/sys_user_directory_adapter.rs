//! 基于 sys_user 表的用户目录适配器

use std::collections::HashMap;

use async_trait::async_trait;
use sea_orm::{ColumnTrait, EntityTrait, QueryFilter};
use server_model::entities::{prelude::SysUser, sys_user::Column as SysUserColumn};

use crate::admin::helper::user_directory::{UserDirectoryError, UserDirectoryPort};
use crate::db_helper;

/// 用户目录适配器
#[derive(Clone)]
pub struct SysUserDirectoryAdapter;

impl SysUserDirectoryAdapter {
    /// 创建新的用户目录适配器
    pub fn new() -> Self {
        Self
    }
}

impl Default for SysUserDirectoryAdapter {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl UserDirectoryPort for SysUserDirectoryAdapter {
    async fn find_display_names(
        &self,
        user_ids: &[String],
    ) -> Result<HashMap<String, String>, UserDirectoryError> {
        // 系统内置的审计值（如 `-1`）不是用户 ID，直接跳过
        let ids: Vec<i32> = user_ids
            .iter()
            .filter_map(|user_id| user_id.parse::<i32>().ok())
            .collect();
        if ids.is_empty() {
            return Ok(HashMap::new());
        }

        let db = db_helper::get_admin_db_connection().await?;
        let users = SysUser::find()
            .filter(SysUserColumn::Id.is_in(ids))
            .all(db)
            .await?;

        Ok(users
            .into_iter()
            .map(|user| {
                let display_name = if user.nick_name.trim().is_empty() {
                    user.username
                } else {
                    user.nick_name
                };
                (user.id.to_string(), display_name)
            })
            .collect())
    }
}
