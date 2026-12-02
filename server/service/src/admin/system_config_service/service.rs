//! 系统配置管理服务实现
//!
//! 白名单里的键才允许改：键未知或值非法一律拒绝，避免后台误改
//! `tb_system_config` 里与运营无关的配置。
//!
//! 配置项分三类（[`ConfigKind`]）：整数项（带展示单位，如 `小时` / `次`）、
//! 文本项（JSON 等，由校验器规范化）与开关项。
//! 单位与换算由**使用配置的那个模块**自己负责，本服务只管「按白名单读 / 写字符串」。

use std::sync::Arc;

use async_trait::async_trait;
use tracing::instrument;

use server_global::{project_info, project_warn};

use super::errors::SystemConfigError;
use super::input::UpdateSystemConfigInput;
use super::output::{SystemConfigItemOutput, SystemConfigListOutput};
use super::ports::{SystemConfigRepositoryPort, SystemConfigValue};

/// 一项可维护的系统配置
pub(super) struct ConfigSpec {
    pub(super) key: &'static str,
    pub(super) description: &'static str,
    pub(super) kind: ConfigKind,
}

/// 配置值类型
#[allow(dead_code)]
pub(super) enum ConfigKind {
    /// 整数项：取值 `1..=max_value`，展示时带单位
    Int {
        default_value: i64,
        max_value: i64,
        /// 展示单位（后台输入框后缀 / 默认值后缀）
        unit: &'static str,
    },
    /// 文本项（JSON 等）：由校验器校验并**规范化**后落库
    Text {
        default_value: &'static str,
        validator: fn(&str) -> Result<String, String>,
    },
    /// 开关项：落库是 `"true"` / `"false"`（后台渲染成开关）
    Bool { default_value: bool },
}

/// 允许后台维护的配置项（白名单）。
///
/// 模板不带业务配置：新增运营可调项时在这里补 key/description/kind，
/// 后台「系统配置」页即自动展示；未知键一律拒绝保存。
const CONFIG_SPECS: [ConfigSpec; 0] = [];

impl ConfigSpec {
    /// 默认值的字符串形式（库里缺失或值非法时回落）
    pub(super) fn default_text(&self) -> String {
        match &self.kind {
            ConfigKind::Int { default_value, .. } => default_value.to_string(),
            ConfigKind::Text { default_value, .. } => (*default_value).to_string(),
            ConfigKind::Bool { default_value } => default_value.to_string(),
        }
    }

    /// 整数项的展示单位；文本项与开关项为 `None`
    pub(super) fn unit(&self) -> Option<&'static str> {
        match &self.kind {
            ConfigKind::Int { unit, .. } => Some(unit),
            ConfigKind::Text { .. } | ConfigKind::Bool { .. } => None,
        }
    }

    /// 是否文本项（后台用文本域编辑）
    pub(super) fn is_text(&self) -> bool {
        matches!(self.kind, ConfigKind::Text { .. })
    }

    /// 是否开关项（后台渲染成开关；值只有 `true` / `false`）
    pub(super) fn is_bool(&self) -> bool {
        matches!(self.kind, ConfigKind::Bool { .. })
    }
}

/// 系统配置管理服务 Trait
#[async_trait]
pub trait TSystemConfigService: Send + Sync {
    /// 列出可维护的配置项（含默认值，供前端渲染与兜底）
    async fn list(&self) -> Result<SystemConfigListOutput, SystemConfigError>;

    /// 按键保存配置（返回保存后的完整列表）
    async fn update(
        &self,
        input: UpdateSystemConfigInput,
        operator: &str,
    ) -> Result<SystemConfigListOutput, SystemConfigError>;
}

/// 系统配置管理服务
pub struct SystemConfigService {
    repo: Arc<dyn SystemConfigRepositoryPort>,
}

impl SystemConfigService {
    pub fn new(repo: Box<dyn SystemConfigRepositoryPort>) -> Self {
        Self {
            repo: Arc::from(repo),
        }
    }

    /// 按键找配置定义；不在白名单里的键直接拒绝
    pub(super) fn spec_of(key: &str) -> Result<&'static ConfigSpec, SystemConfigError> {
        CONFIG_SPECS
            .iter()
            .find(|spec| spec.key == key)
            .ok_or_else(|| {
                project_warn!(
                    "Attempt to modify a non-maintainable system config: key={}",
                    key
                );
                SystemConfigError::UnknownConfigKey(key.to_string())
            })
    }

    /// 校验单个值：整数项必须是 `1..=max` 的整数，文本项交给各自的校验器
    pub(super) fn validate_value(
        spec: &ConfigSpec,
        raw: &str,
    ) -> Result<String, SystemConfigError> {
        let trimmed = raw.trim();

        match &spec.kind {
            ConfigKind::Int { max_value, .. } => match trimmed.parse::<i64>() {
                Ok(value) if value >= 1 && value <= *max_value => Ok(value.to_string()),
                _ => {
                    project_warn!(
                        "Invalid system config value: key={}, value={}, allowed_range=1..={}",
                        spec.key,
                        trimmed,
                        max_value
                    );
                    Err(SystemConfigError::InvalidConfigValue(format!(
                        "{} 必须是 1 ~ {} 之间的整数",
                        spec.key, max_value
                    )))
                },
            },
            ConfigKind::Bool { .. } => match trimmed.to_ascii_lowercase().as_str() {
                // 开关只有两个值：写进库前先规范化，读侧只认 "true"
                "true" | "1" | "yes" | "on" => Ok("true".to_string()),
                "false" | "0" | "no" | "off" => Ok("false".to_string()),
                _ => {
                    project_warn!(
                        "Invalid system config value: key={}, value={}",
                        spec.key,
                        trimmed
                    );
                    Err(SystemConfigError::InvalidConfigValue(format!(
                        "{} 只能是 true 或 false",
                        spec.key
                    )))
                },
            },
            ConfigKind::Text { validator, .. } => validator(trimmed).map_err(|reason| {
                project_warn!(
                    "Invalid system config value: key={}, reason={}",
                    spec.key,
                    reason
                );
                SystemConfigError::InvalidConfigValue(format!("{} {}", spec.key, reason))
            }),
        }
    }

    pub(super) fn to_output(
        spec: &ConfigSpec,
        row: Option<&super::ports::SystemConfigRow>,
    ) -> SystemConfigItemOutput {
        // 库里没有这一行、或值非法被后端回落时，对外统一给默认值
        let value = row
            .and_then(|row| Self::validate_value(spec, &row.config_value).ok())
            .unwrap_or_else(|| spec.default_text());

        SystemConfigItemOutput {
            key: spec.key.to_string(),
            value,
            description: Some(spec.description.to_string()),
            default_value: spec.default_text(),
            unit: spec.unit().map(str::to_string),
            is_text: spec.is_text(),
            is_bool: spec.is_bool(),
            updated_at: row.map(|row| row.updated_at.and_utc().timestamp_millis() as u64),
        }
    }
}

#[async_trait]
impl TSystemConfigService for SystemConfigService {
    #[instrument(skip_all)]
    async fn list(&self) -> Result<SystemConfigListOutput, SystemConfigError> {
        let keys: Vec<String> = CONFIG_SPECS
            .iter()
            .map(|spec| spec.key.to_string())
            .collect();
        let rows = self.repo.find_by_keys(&keys).await?;

        let items = CONFIG_SPECS
            .iter()
            .map(|spec| Self::to_output(spec, rows.iter().find(|row| row.config_key == spec.key)))
            .collect();

        Ok(SystemConfigListOutput { items })
    }

    #[instrument(skip_all)]
    async fn update(
        &self,
        input: UpdateSystemConfigInput,
        operator: &str,
    ) -> Result<SystemConfigListOutput, SystemConfigError> {
        // 先整体校验、再一次性落库：任一项非法就直接返回，
        // 不会出现「前几项已写库、后一项报错」的半截状态
        let mut pending = Vec::with_capacity(input.items.len());
        for item in &input.items {
            let spec = Self::spec_of(&item.key)?;
            let value = Self::validate_value(spec, &item.value)?;
            pending.push(SystemConfigValue {
                key: spec.key.to_string(),
                value,
                description: Some(spec.description.to_string()),
            });
        }

        self.repo.upsert_values(&pending).await?;

        for item in &pending {
            project_info!(
                "System config updated: key={}, value={}, operator={}",
                item.key,
                item.value,
                operator
            );
        }

        self.list().await
    }
}
