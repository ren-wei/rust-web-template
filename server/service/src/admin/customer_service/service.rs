//! 用户运营服务实现
//! 使用依赖注入模式，通过端口抽象外部依赖

use std::collections::HashSet;
use std::sync::Arc;

use async_trait::async_trait;
use server_core::web::page::PaginatedData;
use server_global::project_warn;
use server_model::entities::sea_orm_active_enums::Status;
use server_model::entities::tb_user::Model as TbUserModel;

use super::errors::CustomerError;
use super::input::CustomerPageRequest;
use super::output::CustomerUserOutput;
use super::ports::{CustomerPresencePort, CustomerRepositoryPort};

fn ts_millis(dt: chrono::NaiveDateTime) -> u64 {
    dt.and_utc().timestamp_millis() as u64
}

/// 用户运营服务 Trait
#[async_trait]
pub trait TCustomerService: Send + Sync {
    /// 分页查询注册用户
    async fn list_users(
        &self,
        params: CustomerPageRequest,
    ) -> Result<PaginatedData<CustomerUserOutput>, CustomerError>;

    /// 查询用户详情
    async fn get_user(&self, user_id: i32) -> Result<CustomerUserOutput, CustomerError>;

    /// 启用/禁用用户
    async fn update_status(
        &self,
        user_id: i32,
        status: Status,
    ) -> Result<CustomerUserOutput, CustomerError>;
}

/// 依赖注入的用户运营服务
#[derive(Clone)]
pub struct CustomerService {
    repo: Arc<dyn CustomerRepositoryPort>,
    presence: Arc<dyn CustomerPresencePort>,
}

impl CustomerService {
    /// 创建新的用户运营服务实例
    pub fn new(
        repo: Box<dyn CustomerRepositoryPort>,
        presence: Box<dyn CustomerPresencePort>,
    ) -> Self {
        Self {
            repo: Arc::from(repo),
            presence: Arc::from(presence),
        }
    }

    fn build_user_output(user: &TbUserModel, online_ids: &HashSet<i32>) -> CustomerUserOutput {
        CustomerUserOutput {
            id: user.id,
            username: user.username.clone(),
            avatar: user.avatar.clone(),
            email: user.email.clone(),
            phone_number: user.phone_number.clone(),
            status: user.status.clone(),
            created_at: ts_millis(user.created_at),
            last_login_at: user.last_login_at.map(ts_millis),
            is_online: online_ids.contains(&user.id),
        }
    }

    /// 读取在线心跳；Redis 故障只降级为「都不在线」，不能让用户列表整体打不开
    async fn load_online(&self, ids: &[i32]) -> HashSet<i32> {
        match self.presence.find_online_user_ids(ids).await {
            Ok(online_ids) => online_ids,
            Err(err) => {
                project_warn!(
                    "Failed to load customer online presence, treating all as offline: count={}, err={}",
                    ids.len(),
                    err
                );
                HashSet::new()
            },
        }
    }
}

#[async_trait]
impl TCustomerService for CustomerService {
    async fn list_users(
        &self,
        params: CustomerPageRequest,
    ) -> Result<PaginatedData<CustomerUserOutput>, CustomerError> {
        let page = self.repo.find_paginated_users(&params).await?;
        let ids: Vec<i32> = page.records.iter().map(|u| u.id).collect();
        if ids.is_empty() {
            return Ok(PaginatedData {
                current: page.current,
                size: page.size,
                total: page.total,
                records: vec![],
            });
        }

        let online_ids = self.load_online(&ids).await;
        let records = page
            .records
            .iter()
            .map(|u| Self::build_user_output(u, &online_ids))
            .collect();

        Ok(PaginatedData {
            current: page.current,
            size: page.size,
            total: page.total,
            records,
        })
    }

    async fn get_user(&self, user_id: i32) -> Result<CustomerUserOutput, CustomerError> {
        let user = self.repo.find_user_by_id(user_id).await?.ok_or_else(|| {
            project_warn!("Customer user not found: id={}", user_id);
            CustomerError::UserNotFound(user_id)
        })?;
        let online_ids = self.load_online(&[user_id]).await;
        Ok(Self::build_user_output(&user, &online_ids))
    }

    async fn update_status(
        &self,
        user_id: i32,
        status: Status,
    ) -> Result<CustomerUserOutput, CustomerError> {
        let user = self
            .repo
            .update_status(user_id, status.clone())
            .await?
            .ok_or_else(|| {
                project_warn!("Customer status update target not found: id={}", user_id);
                CustomerError::UserNotFound(user_id)
            })?;
        project_warn!(
            "Customer status updated by admin: user_id={}, status={:?}",
            user_id,
            status
        );
        let online_ids = self.load_online(&[user_id]).await;
        Ok(Self::build_user_output(&user, &online_ids))
    }
}
