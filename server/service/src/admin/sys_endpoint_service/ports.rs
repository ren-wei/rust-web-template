//! 系统端点服务端口定义
//! 使用端口-适配器模式进行依赖隔离

use async_trait::async_trait;
use server_core::web::page::PaginatedData;
use server_model::entities::sys_endpoint::Model as SysEndpointModel;

use super::errors::EndpointError;
use super::input::EndpointPageRequest;

/// 系统端点仓库端口
#[cfg_attr(test, mockall::automock)]
#[async_trait]
pub trait SysEndpointRepositoryPort: Send + Sync {
    /// 查询全部端点
    async fn find_all(&self) -> Result<Vec<SysEndpointModel>, EndpointError>;

    /// 批量新增或更新端点（按 ID 冲突更新）
    async fn upsert_many(&self, endpoints: Vec<SysEndpointModel>) -> Result<(), EndpointError>;

    /// 批量删除端点
    async fn remove_by_ids(&self, ids: Vec<String>) -> Result<(), EndpointError>;

    /// 分页查询端点
    async fn find_paginated(
        &self,
        params: EndpointPageRequest,
    ) -> Result<PaginatedData<SysEndpointModel>, EndpointError>;
}
