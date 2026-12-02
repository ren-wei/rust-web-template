//! 系统域服务实现
//! 使用依赖注入模式，通过端口抽象外部依赖
//!
//! 系统已收敛为单域：域为只读数据，写操作直接返回错误

use async_trait::async_trait;
use std::collections::HashMap;
use std::sync::Arc;
use tracing::instrument;

use server_core::web::page::PaginatedData;
use server_global::project_warn;
use server_model::entities::sys_domain::Model as SysDomainModel;

use super::errors::DomainError;
use super::input::{CreateDomainInput, DomainPageRequest, UpdateDomainInput};
use super::output::SysDomainOutput;
use super::ports::SysDomainRepositoryPort;
use crate::admin::helper::user_directory::UserDirectoryPort;

/// 系统域服务 Trait
#[async_trait]
pub trait TDomainService: Send + Sync {
    /// 分页查询域
    async fn find_paginated_domains(
        &self,
        params: DomainPageRequest,
    ) -> Result<PaginatedData<SysDomainOutput>, DomainError>;

    /// 创建域
    ///
    /// `operator_id` 为操作人用户 ID，写入审计字段 `created_by`
    async fn create_domain(
        &self,
        input: CreateDomainInput,
        operator_id: &str,
    ) -> Result<SysDomainOutput, DomainError>;

    /// 获取域详情
    async fn get_domain(&self, id: &str) -> Result<SysDomainOutput, DomainError>;

    /// 更新域
    async fn update_domain(&self, input: UpdateDomainInput)
    -> Result<SysDomainOutput, DomainError>;

    /// 删除域
    async fn delete_domain(&self, id: &str) -> Result<(), DomainError>;
}

/// 依赖注入的系统域服务
#[derive(Clone)]
pub struct SysDomainService {
    domain_repo: Arc<dyn SysDomainRepositoryPort>,
    user_directory: Arc<dyn UserDirectoryPort>,
}

impl SysDomainService {
    /// 创建新的系统域服务实例
    pub fn new(
        domain_repo: Box<dyn SysDomainRepositoryPort>,
        user_directory: Box<dyn UserDirectoryPort>,
    ) -> Self {
        Self {
            domain_repo: Arc::from(domain_repo),
            user_directory: Arc::from(user_directory),
        }
    }

    /// 解析域 ID
    fn parse_domain_id(&self, id: &str) -> Result<i32, DomainError> {
        id.parse().map_err(|_| {
            project_warn!("Invalid domain ID: id={}", id);
            DomainError::DomainNotFound
        })
    }

    /// 批量解析审计字段 `created_by`（用户 ID）对应的显示名称
    async fn resolve_created_by_names(
        &self,
        domains: &[SysDomainModel],
    ) -> Result<HashMap<String, String>, DomainError> {
        let user_ids: Vec<String> = domains
            .iter()
            .map(|domain| domain.created_by.clone())
            .collect();
        self.user_directory
            .find_display_names(&user_ids)
            .await
            .map_err(DomainError::from)
    }

    /// 域实体 → 输出，并回填创建人名称
    fn build_output(domain: SysDomainModel, names: &HashMap<String, String>) -> SysDomainOutput {
        let created_by_name = names.get(&domain.created_by).cloned();
        SysDomainOutput::from(domain).with_created_by_name(created_by_name)
    }

    /// 单个域实体 → 输出，并回填创建人名称
    async fn output_with_creator_name(
        &self,
        domain: SysDomainModel,
    ) -> Result<SysDomainOutput, DomainError> {
        let names = self
            .resolve_created_by_names(std::slice::from_ref(&domain))
            .await?;
        Ok(Self::build_output(domain, &names))
    }
}

#[async_trait]
impl TDomainService for SysDomainService {
    #[instrument(skip_all)]
    async fn find_paginated_domains(
        &self,
        params: DomainPageRequest,
    ) -> Result<PaginatedData<SysDomainOutput>, DomainError> {
        let data = self.domain_repo.find_paginated(params).await?;
        let names = self.resolve_created_by_names(&data.records).await?;

        Ok(PaginatedData {
            current: data.current,
            size: data.size,
            total: data.total,
            records: data
                .records
                .into_iter()
                .map(|domain| Self::build_output(domain, &names))
                .collect(),
        })
    }

    #[instrument(skip_all)]
    async fn create_domain(
        &self,
        input: CreateDomainInput,
        _operator_id: &str,
    ) -> Result<SysDomainOutput, DomainError> {
        project_warn!(
            "System is single-domain; creating domains is not allowed: code={}",
            input.code
        );
        Err(DomainError::SingleDomainOnly)
    }

    #[instrument(skip_all)]
    async fn get_domain(&self, id: &str) -> Result<SysDomainOutput, DomainError> {
        let id_i32 = self.parse_domain_id(id)?;
        let domain = self.domain_repo.find_by_id(id_i32).await?.ok_or_else(|| {
            project_warn!("Domain not found: id={}", id);
            DomainError::DomainNotFound
        })?;
        self.output_with_creator_name(domain).await
    }

    #[instrument(skip_all)]
    async fn update_domain(
        &self,
        input: UpdateDomainInput,
    ) -> Result<SysDomainOutput, DomainError> {
        project_warn!(
            "System is single-domain; modifying domains is not allowed: id={}",
            input.id
        );
        Err(DomainError::SingleDomainOnly)
    }

    #[instrument(skip_all)]
    async fn delete_domain(&self, id: &str) -> Result<(), DomainError> {
        project_warn!(
            "System is single-domain; deleting domains is not allowed: id={}",
            id
        );
        Err(DomainError::SingleDomainOnly)
    }
}
