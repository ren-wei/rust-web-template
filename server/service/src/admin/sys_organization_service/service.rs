//! 系统组织服务实现
//! 使用依赖注入模式，通过端口抽象外部依赖

use async_trait::async_trait;
use std::sync::Arc;
use tracing::instrument;

use server_core::web::page::PaginatedData;
use server_model::entities::sys_organization::Model as SysOrganizationModel;

use super::errors::OrganizationError;
use super::input::OrganizationPageRequest;
use super::ports::SysOrganizationRepositoryPort;

/// 系统组织服务 Trait
#[async_trait]
pub trait TOrganizationService: Send + Sync {
    /// 分页查询组织
    async fn find_paginated_organizations(
        &self,
        params: OrganizationPageRequest,
    ) -> Result<PaginatedData<SysOrganizationModel>, OrganizationError>;
}

/// 依赖注入的系统组织服务
#[derive(Clone)]
pub struct SysOrganizationService {
    organization_repo: Arc<dyn SysOrganizationRepositoryPort>,
}

impl SysOrganizationService {
    /// 创建新的系统组织服务实例
    pub fn new(organization_repo: Box<dyn SysOrganizationRepositoryPort>) -> Self {
        Self {
            organization_repo: Arc::from(organization_repo),
        }
    }
}

#[async_trait]
impl TOrganizationService for SysOrganizationService {
    #[instrument(skip_all)]
    async fn find_paginated_organizations(
        &self,
        params: OrganizationPageRequest,
    ) -> Result<PaginatedData<SysOrganizationModel>, OrganizationError> {
        self.organization_repo.find_paginated(params).await
    }
}
