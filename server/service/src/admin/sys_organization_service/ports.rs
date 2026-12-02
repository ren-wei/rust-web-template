//! 系统组织服务端口定义
//! 使用端口-适配器模式进行依赖隔离

use async_trait::async_trait;
use server_core::web::page::PaginatedData;
use server_model::entities::sys_organization::Model as SysOrganizationModel;

use super::errors::OrganizationError;
use super::input::OrganizationPageRequest;

/// 系统组织仓库端口
#[cfg_attr(test, mockall::automock)]
#[async_trait]
pub trait SysOrganizationRepositoryPort: Send + Sync {
    /// 分页查询组织
    async fn find_paginated(
        &self,
        params: OrganizationPageRequest,
    ) -> Result<PaginatedData<SysOrganizationModel>, OrganizationError>;
}
