//! 系统配置管理服务端口定义

use async_trait::async_trait;
use chrono::NaiveDateTime;

use super::errors::SystemConfigError;

/// 系统配置行（读路径用到的最小字段）
#[derive(Debug, Clone)]
pub struct SystemConfigRow {
    pub config_key: String,
    pub config_value: String,
    pub description: Option<String>,
    /// 该键在库里的更新时间（`updated_at`）
    pub updated_at: NaiveDateTime,
}

/// 一次批量保存里的一项配置（服务层已校验完毕，仓储只管按事务写下去）
#[derive(Debug, Clone)]
pub struct SystemConfigValue {
    pub key: String,
    pub value: String,
    pub description: Option<String>,
}

/// 系统配置管理仓库端口
#[cfg_attr(test, mockall::automock)]
#[async_trait]
pub trait SystemConfigRepositoryPort: Send + Sync {
    /// 按配置键批量读取生效行（`is_active = true`）
    async fn find_by_keys(
        &self,
        keys: &[String],
    ) -> Result<Vec<SystemConfigRow>, SystemConfigError>;

    /// 批量按键写入配置值（已存在则更新，不存在则插入）：
    /// 同一个事务里写完，任一项失败整体回滚，不留「改了一半」的配置
    /// （`admin` 连接，`tb_system_config` 未启用 RLS）
    async fn upsert_values(&self, items: &[SystemConfigValue]) -> Result<(), SystemConfigError>;
}
