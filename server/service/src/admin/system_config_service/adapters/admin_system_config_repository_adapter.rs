//! 系统配置管理仓库适配器
//!
//! `tb_system_config` 没有启用 RLS、`admin` 角色有 `SELECT, INSERT, UPDATE`，
//! 因此读写都用 admin 连接，不需要设置 RLS 会话变量。

use async_trait::async_trait;
use chrono::Utc;
use sea_orm::{ActiveModelTrait, ColumnTrait, EntityTrait, QueryFilter, Set, TransactionTrait};

use crate::db_helper;
use server_model::entities::tb_system_config;

use super::super::errors::SystemConfigError;
use super::super::ports::{SystemConfigRepositoryPort, SystemConfigRow, SystemConfigValue};

/// 系统配置管理仓库适配器
#[derive(Clone)]
pub struct AdminSystemConfigRepositoryAdapter;

impl AdminSystemConfigRepositoryAdapter {
    pub fn new() -> Self {
        Self
    }
}

impl Default for AdminSystemConfigRepositoryAdapter {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl SystemConfigRepositoryPort for AdminSystemConfigRepositoryAdapter {
    async fn find_by_keys(
        &self,
        keys: &[String],
    ) -> Result<Vec<SystemConfigRow>, SystemConfigError> {
        let db = db_helper::get_admin_db_connection().await?;

        let rows = tb_system_config::Entity::find()
            .filter(tb_system_config::Column::ConfigKey.is_in(keys.to_vec()))
            .filter(tb_system_config::Column::IsActive.eq(true))
            .all(db)
            .await?;

        Ok(rows
            .into_iter()
            .map(|row| SystemConfigRow {
                config_key: row.config_key,
                config_value: row.config_value,
                description: row.description,
                updated_at: row.updated_at,
            })
            .collect())
    }

    async fn upsert_values(&self, items: &[SystemConfigValue]) -> Result<(), SystemConfigError> {
        let db = db_helper::get_admin_db_connection().await?;
        let txn = db.begin().await?;
        let now = Utc::now().naive_utc();

        for item in items {
            let existing = tb_system_config::Entity::find()
                .filter(tb_system_config::Column::ConfigKey.eq(item.key.as_str()))
                .one(&txn)
                .await?;

            match existing {
                Some(row) => {
                    let mut active: tb_system_config::ActiveModel = row.into();
                    active.config_value = Set(item.value.clone());
                    if let Some(description) = item.description.clone() {
                        active.description = Set(Some(description));
                    }
                    active.is_active = Set(true);
                    active.updated_at = Set(now);
                    active.update(&txn).await?;
                },
                None => {
                    tb_system_config::ActiveModel {
                        config_key: Set(item.key.clone()),
                        config_value: Set(item.value.clone()),
                        description: Set(item.description.clone()),
                        is_active: Set(true),
                        created_at: Set(now),
                        updated_at: Set(now),
                        ..Default::default()
                    }
                    .insert(&txn)
                    .await?;
                },
            }
        }

        txn.commit().await?;

        Ok(())
    }
}
