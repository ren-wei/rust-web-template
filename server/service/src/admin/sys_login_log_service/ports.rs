//! 登录日志服务端口定义
//! 使用端口-适配器模式进行依赖隔离

use async_trait::async_trait;
use server_core::web::page::PaginatedData;
use server_model::entities::sys_login_log::Model as SysLoginLogModel;

use super::errors::LoginLogError;
use super::input::{LoginLogExportRequest, LoginLogPageRequest};

/// 登录日志仓库端口
#[cfg_attr(test, mockall::automock)]
#[async_trait]
pub trait SysLoginLogRepositoryPort: Send + Sync {
    /// 分页查询登录日志
    async fn find_paginated(
        &self,
        params: LoginLogPageRequest,
    ) -> Result<PaginatedData<SysLoginLogModel>, LoginLogError>;

    /// 按筛选条件查询导出用的登录日志
    async fn find_for_export(
        &self,
        params: LoginLogExportRequest,
    ) -> Result<Vec<SysLoginLogModel>, LoginLogError>;
}
