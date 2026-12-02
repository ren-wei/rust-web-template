//! 系统域服务端口定义
//! 使用端口-适配器模式进行依赖隔离

use async_trait::async_trait;
use server_core::web::page::PaginatedData;
use server_model::entities::sys_domain::Model as SysDomainModel;

use super::errors::DomainError;
use super::input::DomainPageRequest;

/// 系统域仓库端口
///
/// 系统已收敛为单域：域为只读数据，端口只提供查询能力。
#[cfg_attr(test, mockall::automock)]
#[async_trait]
pub trait SysDomainRepositoryPort: Send + Sync {
    /// 分页查询域
    async fn find_paginated(
        &self,
        params: DomainPageRequest,
    ) -> Result<PaginatedData<SysDomainModel>, DomainError>;

    /// 根据 ID 查询域
    async fn find_by_id(&self, id: i32) -> Result<Option<SysDomainModel>, DomainError>;
}
