//! AccessKey 仓库适配器
//! 使用 SeaORM 实现 AccessKey 的数据库操作，并同步注册到签名验证器

use async_trait::async_trait;
use chrono::Local;
use sea_orm::{
    ActiveModelTrait, ColumnTrait, Condition, DatabaseTransaction, EntityTrait, PaginatorTrait,
    QueryFilter, Set, TransactionTrait,
};
use server_core::{sign::ValidatorType, web::page::PaginatedData};
use server_global::project_warn;
use server_model::entities::{
    prelude::SysAccessKey,
    sys_access_key::{
        ActiveModel as SysAccessKeyActiveModel, Column as SysAccessKeyColumn,
        Model as SysAccessKeyModel,
    },
};
use ulid::Ulid;

use crate::admin::sys_access_key_service::input::{AccessKeyPageRequest, CreateAccessKeyInput};
use crate::{
    admin::sys_access_key_service::{errors::AccessKeyError, ports::SysAccessKeyRepositoryPort},
    db_helper,
};

/// AccessKey 仓库适配器
#[derive(Clone)]
pub struct SysAccessKeyRepositoryAdapter;

impl SysAccessKeyRepositoryAdapter {
    /// 创建新的 AccessKey 仓库适配器
    pub fn new() -> Self {
        Self
    }

    /// 在事务中创建 AccessKey 并注册到验证器
    async fn create_in_transaction(
        &self,
        txn: &DatabaseTransaction,
        access_key: SysAccessKeyActiveModel,
    ) -> Result<SysAccessKeyModel, AccessKeyError> {
        let result = access_key.insert(txn).await?;

        server_core::sign::add_key(ValidatorType::Simple, &result.access_key_id, None).await;
        server_core::sign::add_key(
            ValidatorType::Complex,
            &result.access_key_id,
            Some(&result.access_key_secret),
        )
        .await;

        Ok(result)
    }

    /// 在事务中删除 AccessKey 并同步移除验证器注册
    async fn delete_in_transaction(
        &self,
        txn: &DatabaseTransaction,
        id: i32,
    ) -> Result<(), AccessKeyError> {
        let access_key = SysAccessKey::find_by_id(id)
            .one(txn)
            .await?
            .ok_or_else(|| {
                project_warn!("AccessKey not found: id={}", id);
                AccessKeyError::AccessKeyNotFound
            })?;

        SysAccessKey::delete_by_id(id).exec(txn).await?;

        server_core::sign::remove_key(ValidatorType::Simple, &access_key.access_key_id).await;
        server_core::sign::remove_key(ValidatorType::Complex, &access_key.access_key_id).await;

        Ok(())
    }
}

impl Default for SysAccessKeyRepositoryAdapter {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl SysAccessKeyRepositoryPort for SysAccessKeyRepositoryAdapter {
    async fn find_paginated(
        &self,
        params: AccessKeyPageRequest,
    ) -> Result<PaginatedData<SysAccessKeyModel>, AccessKeyError> {
        let db = db_helper::get_admin_db_connection().await?;
        let mut query = SysAccessKey::find();

        if let Some(ref keywords) = params.keywords {
            query =
                query.filter(Condition::any().add(SysAccessKeyColumn::Domain.contains(keywords)));
        }

        let total = query.clone().count(db).await?;
        let records = query
            .paginate(db, params.page_details.size)
            .fetch_page(params.page_details.current - 1)
            .await?;

        Ok(PaginatedData {
            current: params.page_details.current,
            size: params.page_details.size,
            total,
            records,
        })
    }

    async fn create(
        &self,
        input: CreateAccessKeyInput,
        operator_id: &str,
    ) -> Result<SysAccessKeyModel, AccessKeyError> {
        let db = db_helper::get_admin_db_connection().await?;
        let txn = db.begin().await?;

        let access_key = SysAccessKeyActiveModel {
            domain: Set(input.domain),
            status: Set(input.status),
            description: Set(input.description),
            access_key_id: Set(format!("AK{}", Ulid::new().to_string())),
            access_key_secret: Set(format!("SK{}", Ulid::new().to_string())),
            created_at: Set(Local::now().naive_local()),
            created_by: Set(operator_id.to_string()),
            ..Default::default()
        };

        let result = match self.create_in_transaction(&txn, access_key).await {
            Ok(result) => {
                txn.commit().await?;
                result
            },
            Err(e) => {
                let _ = txn.rollback().await;
                return Err(e);
            },
        };

        Ok(result)
    }

    async fn delete(&self, id: i32) -> Result<(), AccessKeyError> {
        let db = db_helper::get_admin_db_connection().await?;
        let txn = db.begin().await?;

        match self.delete_in_transaction(&txn, id).await {
            Ok(()) => {
                txn.commit().await?;
                Ok(())
            },
            Err(e) => {
                let _ = txn.rollback().await;
                Err(e)
            },
        }
    }

    async fn initialize_registry(&self) -> Result<(), AccessKeyError> {
        let db = db_helper::get_admin_db_connection().await?;
        let access_keys = SysAccessKey::find().all(db).await?;

        for access_key in access_keys {
            server_core::sign::add_key(ValidatorType::Simple, &access_key.access_key_id, None)
                .await;
            server_core::sign::add_key(
                ValidatorType::Complex,
                &access_key.access_key_id,
                Some(&access_key.access_key_secret),
            )
            .await;
        }

        Ok(())
    }
}
