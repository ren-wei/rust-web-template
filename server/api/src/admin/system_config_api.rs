//! 系统配置 API（后台运营）
//!
//! 只维护白名单里的配置项（白名单定义见 `system_config_service::CONFIG_SPECS`），
//! 键的合法性由服务层兜底：未知键一律拒绝保存。

use std::sync::Arc;

use axum::Extension;
use serde::{Deserialize, Serialize};
use server_core::web::{auth::User, error::AppError, res::Res, validator::ValidatedForm};
use server_service::admin::system_config_service::input::SystemConfigItemInput;
use server_service::admin::system_config_service::input::UpdateSystemConfigInput;
use server_service::admin::{SystemConfigService, TSystemConfigService};
use utoipa::ToSchema;
use validator::Validate;

// ==================== 请求定义 ====================

/// 单个配置项
#[derive(Debug, Deserialize, Serialize, Validate, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct SystemConfigItemRequest {
    /// 配置键，必须在可维护白名单内
    #[validate(length(min = 1, max = 100, message = "配置键长度非法"))]
    pub key: String,
    /// 配置值：整数项是 1 ~ 上限之间的整数，文本项是规范化后的 JSON 文本
    #[validate(length(min = 1, max = 2000, message = "配置值长度非法"))]
    pub value: String,
}

/// 保存系统配置请求
#[derive(Debug, Deserialize, Validate, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct UpdateSystemConfigRequest {
    /// 待保存的配置项（未提及的键保持原值）
    #[validate(length(min = 1, max = 10, message = "每次至少提交一项配置"))]
    #[validate(nested)]
    pub items: Vec<SystemConfigItemRequest>,
}

// ==================== 响应定义 ====================

/// 单个配置项响应
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct SystemConfigItemResponse {
    pub key: String,
    pub value: String,
    pub description: Option<String>,
    /// 默认值（值为空 / 非法时后端回落的值）
    pub default_value: String,
    /// 整数项的展示单位（如 `小时` / `次`）；文本项与开关项为 null
    pub unit: Option<String>,
    /// 是否文本项（后台用文本域编辑；整数项用数字输入框）
    pub is_text: bool,
    /// 是否开关项（后台渲染成开关，值只有 `true` / `false`）
    pub is_bool: bool,
    /// 最近更新时间（毫秒时间戳），库里还没有这一行时为 null
    pub updated_at: Option<u64>,
}

/// 系统配置列表响应
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct SystemConfigListResponse {
    pub items: Vec<SystemConfigItemResponse>,
}

impl From<server_service::admin::system_config_service::output::SystemConfigItemOutput>
    for SystemConfigItemResponse
{
    fn from(
        value: server_service::admin::system_config_service::output::SystemConfigItemOutput,
    ) -> Self {
        Self {
            key: value.key,
            value: value.value,
            description: value.description,
            default_value: value.default_value,
            unit: value.unit,
            is_text: value.is_text,
            is_bool: value.is_bool,
            updated_at: value.updated_at,
        }
    }
}

impl From<server_service::admin::system_config_service::output::SystemConfigListOutput>
    for SystemConfigListResponse
{
    fn from(
        value: server_service::admin::system_config_service::output::SystemConfigListOutput,
    ) -> Self {
        Self {
            items: value.items.into_iter().map(Into::into).collect(),
        }
    }
}

// ==================== 接口实现 ====================

/// 查看系统配置
#[utoipa::path(
    get,
    path = "/admin/settings/system",
    tag = "admin/system-config",
    responses((status = 200, description = "系统配置列表", body = SystemConfigListResponse))
)]
pub async fn get_system_config(
    Extension(service): Extension<Arc<SystemConfigService>>,
) -> Result<Res<SystemConfigListResponse>, AppError> {
    let output = service.list().await?;
    Ok(Res::new_data(output.into()))
}

/// 保存系统配置
#[utoipa::path(
    put,
    path = "/admin/settings/system",
    tag = "admin/system-config",
    request_body = UpdateSystemConfigRequest,
    responses((status = 200, description = "保存后的系统配置", body = SystemConfigListResponse))
)]
pub async fn update_system_config(
    Extension(user): Extension<User>,
    Extension(service): Extension<Arc<SystemConfigService>>,
    ValidatedForm(input): ValidatedForm<UpdateSystemConfigRequest>,
) -> Result<Res<SystemConfigListResponse>, AppError> {
    let output = service
        .update(
            UpdateSystemConfigInput {
                items: input
                    .items
                    .into_iter()
                    .map(|item| SystemConfigItemInput {
                        key: item.key,
                        value: item.value,
                    })
                    .collect(),
            },
            &user.username(),
        )
        .await?;

    Ok(Res::new_data(output.into()))
}

pub mod openapi {
    use utoipa::OpenApi;

    #[derive(OpenApi)]
    #[openapi(
        paths(super::get_system_config, super::update_system_config),
        components(schemas(
            super::SystemConfigItemRequest,
            super::UpdateSystemConfigRequest,
            super::SystemConfigItemResponse,
            super::SystemConfigListResponse,
        ))
    )]
    pub struct SystemConfigApiDoc;

    pub fn openapi() -> utoipa::openapi::OpenApi {
        SystemConfigApiDoc::openapi()
    }
}
