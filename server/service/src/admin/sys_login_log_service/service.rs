//! 登录日志服务实现
//! 使用依赖注入模式，通过端口抽象外部依赖

use async_trait::async_trait;
use std::sync::Arc;
use tracing::instrument;

use server_core::web::page::PaginatedData;

use crate::admin::helper::csv_helper;

use super::errors::LoginLogError;
use super::input::{LoginLogExportRequest, LoginLogPageRequest};
use super::output::SysLoginLogModel;
use super::ports::SysLoginLogRepositoryPort;

/// 登录日志服务 Trait
#[async_trait]
pub trait TLoginLogService: Send + Sync {
    /// 分页查询登录日志
    async fn find_paginated_login_logs(
        &self,
        params: LoginLogPageRequest,
    ) -> Result<PaginatedData<SysLoginLogModel>, LoginLogError>;

    /// 导出登录日志为 CSV
    async fn export_login_logs(
        &self,
        params: LoginLogExportRequest,
    ) -> Result<String, LoginLogError>;
}

/// 依赖注入的登录日志服务
#[derive(Clone)]
pub struct SysLoginLogService {
    login_log_repo: Arc<dyn SysLoginLogRepositoryPort>,
}

impl SysLoginLogService {
    /// 创建新的登录日志服务实例
    pub fn new(login_log_repo: Box<dyn SysLoginLogRepositoryPort>) -> Self {
        Self {
            login_log_repo: Arc::from(login_log_repo),
        }
    }
}

#[async_trait]
impl TLoginLogService for SysLoginLogService {
    #[instrument(skip_all)]
    async fn find_paginated_login_logs(
        &self,
        params: LoginLogPageRequest,
    ) -> Result<PaginatedData<SysLoginLogModel>, LoginLogError> {
        let page = self.login_log_repo.find_paginated(params).await?;

        Ok(PaginatedData {
            current: page.current,
            size: page.size,
            total: page.total,
            records: page
                .records
                .into_iter()
                .map(SysLoginLogModel::from)
                .collect(),
        })
    }

    #[instrument(skip_all)]
    async fn export_login_logs(
        &self,
        params: LoginLogExportRequest,
    ) -> Result<String, LoginLogError> {
        let records = self.login_log_repo.find_for_export(params).await?;

        let rows = records
            .iter()
            .map(|record| {
                vec![
                    record.login_time.to_string(),
                    record.username.clone(),
                    record.domain.clone(),
                    record.r#type.clone(),
                    record.result.clone(),
                    record.fail_reason.clone().unwrap_or_default(),
                    record.ip.clone(),
                    record.address.clone(),
                    record.user_agent.clone(),
                    record.request_id.clone(),
                ]
            })
            .collect::<Vec<_>>();

        Ok(csv_helper::build(
            &[
                "登录时间",
                "账号",
                "域",
                "类型",
                "结果",
                "失败原因",
                "IP",
                "地址",
                "User-Agent",
                "请求ID",
            ],
            &rows,
        ))
    }
}
