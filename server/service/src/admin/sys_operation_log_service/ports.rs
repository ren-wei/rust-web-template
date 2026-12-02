//! 操作日志服务端口定义
//! 使用端口-适配器模式进行依赖隔离

use async_trait::async_trait;
use server_core::web::page::PaginatedData;
use server_global::global::OperationLogContext;
use server_model::entities::sys_operation_log::Model as SysOperationLogModel;

use super::errors::OperationLogError;
use super::input::{OperationLogExportRequest, OperationLogPageRequest};

/// 操作日志仓库端口
#[cfg_attr(test, mockall::automock)]
#[async_trait]
pub trait SysOperationLogRepositoryPort: Send + Sync {
    /// 分页查询操作日志
    async fn find_paginated(
        &self,
        params: OperationLogPageRequest,
    ) -> Result<PaginatedData<SysOperationLogModel>, OperationLogError>;

    /// 按筛选条件查询导出用的操作日志
    async fn find_for_export(
        &self,
        params: OperationLogExportRequest,
    ) -> Result<Vec<SysOperationLogModel>, OperationLogError>;

    /// 写入操作日志事件
    async fn insert(&self, event: &OperationLogContext) -> Result<(), OperationLogError>;
}
