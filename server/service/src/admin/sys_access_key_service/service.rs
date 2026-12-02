//! AccessKey 服务实现
//! 使用依赖注入模式，通过端口抽象外部依赖

use std::any::Any;
use std::collections::HashMap;
use std::sync::Arc;

use async_trait::async_trait;
use server_core::{sign::ApiKeyEvent, web::page::PaginatedData};
use server_global::{project_info, project_warn};
use server_model::entities::sys_access_key::Model as SysAccessKeyModel;
use tracing::instrument;

use super::errors::AccessKeyError;
use super::input::{AccessKeyPageRequest, CreateAccessKeyInput};
use super::output::SysAccessKeyOutput;
use super::ports::SysAccessKeyRepositoryPort;
use crate::admin::helper::user_directory::UserDirectoryPort;

/// AccessKey 服务 Trait
#[async_trait]
pub trait TAccessKeyService: Send + Sync {
    /// 分页查询 AccessKey
    async fn find_paginated_access_keys(
        &self,
        params: AccessKeyPageRequest,
    ) -> Result<PaginatedData<SysAccessKeyOutput>, AccessKeyError>;

    /// 创建 AccessKey
    ///
    /// `operator_id` 为操作人用户 ID，写入审计字段 `created_by`
    async fn create_access_key(
        &self,
        input: CreateAccessKeyInput,
        operator_id: &str,
    ) -> Result<SysAccessKeyOutput, AccessKeyError>;

    /// 删除 AccessKey
    async fn delete_access_key(&self, id: &str) -> Result<(), AccessKeyError>;

    /// 初始化 AccessKey（注册到验证器）
    async fn initialize_access_key(&self) -> Result<(), AccessKeyError>;
}

/// 依赖注入的 AccessKey 服务
#[derive(Clone)]
pub struct SysAccessKeyService {
    access_key_repo: Arc<dyn SysAccessKeyRepositoryPort>,
    user_directory: Arc<dyn UserDirectoryPort>,
}

impl SysAccessKeyService {
    /// 创建新的 AccessKey 服务实例
    pub fn new(
        access_key_repo: Box<dyn SysAccessKeyRepositoryPort>,
        user_directory: Box<dyn UserDirectoryPort>,
    ) -> Self {
        Self {
            access_key_repo: Arc::from(access_key_repo),
            user_directory: Arc::from(user_directory),
        }
    }

    /// 批量解析审计字段 `created_by`（用户 ID）对应的显示名称
    async fn resolve_created_by_names(
        &self,
        access_keys: &[SysAccessKeyModel],
    ) -> Result<HashMap<String, String>, AccessKeyError> {
        let user_ids: Vec<String> = access_keys
            .iter()
            .map(|access_key| access_key.created_by.clone())
            .collect();
        self.user_directory
            .find_display_names(&user_ids)
            .await
            .map_err(AccessKeyError::from)
    }

    /// AccessKey 实体 → 输出，并回填创建人名称
    fn build_output(
        access_key: SysAccessKeyModel,
        names: &HashMap<String, String>,
    ) -> SysAccessKeyOutput {
        let created_by_name = names.get(&access_key.created_by).cloned();
        SysAccessKeyOutput::from(access_key).with_created_by_name(created_by_name)
    }
}

#[async_trait]
impl TAccessKeyService for SysAccessKeyService {
    #[instrument(skip_all)]
    async fn find_paginated_access_keys(
        &self,
        params: AccessKeyPageRequest,
    ) -> Result<PaginatedData<SysAccessKeyOutput>, AccessKeyError> {
        let data = self.access_key_repo.find_paginated(params).await?;
        let names = self.resolve_created_by_names(&data.records).await?;

        Ok(PaginatedData {
            current: data.current,
            size: data.size,
            total: data.total,
            records: data
                .records
                .into_iter()
                .map(|access_key| Self::build_output(access_key, &names))
                .collect(),
        })
    }

    #[instrument(skip_all)]
    async fn create_access_key(
        &self,
        input: CreateAccessKeyInput,
        operator_id: &str,
    ) -> Result<SysAccessKeyOutput, AccessKeyError> {
        let access_key = self.access_key_repo.create(input, operator_id).await?;
        let names = self
            .resolve_created_by_names(std::slice::from_ref(&access_key))
            .await?;
        Ok(Self::build_output(access_key, &names))
    }

    #[instrument(skip_all)]
    async fn delete_access_key(&self, id: &str) -> Result<(), AccessKeyError> {
        let id_i32: i32 = id.parse().map_err(|_| {
            project_warn!("Invalid AccessKey ID: id={}", id);
            AccessKeyError::AccessKeyNotFound
        })?;
        self.access_key_repo.delete(id_i32).await
    }

    #[instrument(skip_all)]
    async fn initialize_access_key(&self) -> Result<(), AccessKeyError> {
        self.access_key_repo.initialize_registry().await
    }
}

/// API Key 校验事件监听器
#[instrument(skip(rx))]
pub async fn api_key_validate_listener(
    mut rx: tokio::sync::mpsc::UnboundedReceiver<Box<dyn Any + Send>>,
) {
    while let Some(event) = rx.recv().await {
        if let Some(api_key_event) = event.downcast_ref::<ApiKeyEvent>() {
            project_info!("API key validated: {:?}", api_key_event);
        }
    }
}
