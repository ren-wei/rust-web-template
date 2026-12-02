//! 用户运营服务端口定义
//! 使用端口-适配器模式进行依赖隔离

use async_trait::async_trait;
use std::collections::HashSet;

use server_core::web::page::PaginatedData;
use server_model::entities::sea_orm_active_enums::Status;
use server_model::entities::tb_user::Model as TbUserModel;

use super::errors::CustomerError;
use super::input::CustomerPageRequest;

/// 用户运营仓库端口。
///
/// 新增账号维度的运营能力（标签、封禁原因等）时在这里补方法，
/// 由 `adapters/customer_repository_adapter.rs` 落地查询。
#[cfg_attr(test, mockall::automock)]
#[async_trait]
pub trait CustomerRepositoryPort: Send + Sync {
    /// 分页查询注册用户
    async fn find_paginated_users(
        &self,
        params: &CustomerPageRequest,
    ) -> Result<PaginatedData<TbUserModel>, CustomerError>;

    /// 根据 ID 查询注册用户
    async fn find_user_by_id(&self, user_id: i32) -> Result<Option<TbUserModel>, CustomerError>;

    /// 更新用户状态（启用/禁用）
    async fn update_status(
        &self,
        user_id: i32,
        status: Status,
    ) -> Result<Option<TbUserModel>, CustomerError>;
}

/// 用户在线状态端口
///
/// 心跳由 APP 认证中间件写入 Redis（见 `server_core::web::presence`）：5 分钟内有请求即视为在线。
#[cfg_attr(test, mockall::automock)]
#[async_trait]
pub trait CustomerPresencePort: Send + Sync {
    /// 返回给定用户中当前在线（心跳键未过期）的用户 ID
    async fn find_online_user_ids(&self, user_ids: &[i32]) -> Result<HashSet<i32>, CustomerError>;
}
