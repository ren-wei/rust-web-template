//! AccessKey 服务端口定义
//! 使用端口-适配器模式进行依赖隔离

use async_trait::async_trait;
use server_core::web::page::PaginatedData;
use server_model::entities::sys_access_key::Model as SysAccessKeyModel;

use super::errors::AccessKeyError;
use super::input::{AccessKeyPageRequest, CreateAccessKeyInput};

/// AccessKey 仓库端口
#[cfg_attr(test, mockall::automock)]
#[async_trait]
pub trait SysAccessKeyRepositoryPort: Send + Sync {
    /// 分页查询 AccessKey
    async fn find_paginated(
        &self,
        params: AccessKeyPageRequest,
    ) -> Result<PaginatedData<SysAccessKeyModel>, AccessKeyError>;

    /// 创建 AccessKey（事务内落库并注册到验证器）
    ///
    /// `operator_id` 为操作人用户 ID，写入审计字段 `created_by`
    async fn create(
        &self,
        input: CreateAccessKeyInput,
        operator_id: &str,
    ) -> Result<SysAccessKeyModel, AccessKeyError>;

    /// 删除 AccessKey（事务内删除并同步移除验证器注册）
    async fn delete(&self, id: i32) -> Result<(), AccessKeyError>;

    /// 初始化时将全部 AccessKey 注册到验证器
    async fn initialize_registry(&self) -> Result<(), AccessKeyError>;
}
