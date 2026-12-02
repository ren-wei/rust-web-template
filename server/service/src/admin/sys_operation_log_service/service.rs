//! 操作日志服务实现
//! 使用依赖注入模式，通过端口抽象外部依赖

use std::any::Any;
use std::sync::Arc;

use async_trait::async_trait;
use server_core::web::page::PaginatedData;
use server_global::global::OperationLogContext;
use server_global::project_error;
use tracing::instrument;

use crate::admin::helper::csv_helper;

use super::errors::OperationLogError;
use super::input::{OperationLogExportRequest, OperationLogPageRequest};
use super::output::{SysOperationLogModel as SysOperationLogOutput, normalize_module_name};
use super::ports::SysOperationLogRepositoryPort;

/// 操作日志服务 Trait
#[async_trait]
pub trait TOperationLogService: Send + Sync {
    /// 分页查询操作日志
    async fn find_paginated_operation_logs(
        &self,
        params: OperationLogPageRequest,
    ) -> Result<PaginatedData<SysOperationLogOutput>, OperationLogError>;

    /// 导出操作日志为 CSV
    async fn export_operation_logs(
        &self,
        params: OperationLogExportRequest,
    ) -> Result<String, OperationLogError>;

    /// 处理操作日志事件并落库
    async fn handle_operation_log_event(
        &self,
        event: &OperationLogContext,
    ) -> Result<(), OperationLogError>;
}

/// 依赖注入的操作日志服务
#[derive(Clone)]
pub struct SysOperationLogService {
    operation_log_repo: Arc<dyn SysOperationLogRepositoryPort>,
}

impl SysOperationLogService {
    /// 创建新的操作日志服务实例
    pub fn new(operation_log_repo: Box<dyn SysOperationLogRepositoryPort>) -> Self {
        Self {
            operation_log_repo: Arc::from(operation_log_repo),
        }
    }
}

#[async_trait]
impl TOperationLogService for SysOperationLogService {
    #[instrument(skip_all)]
    async fn find_paginated_operation_logs(
        &self,
        params: OperationLogPageRequest,
    ) -> Result<PaginatedData<SysOperationLogOutput>, OperationLogError> {
        let page = self.operation_log_repo.find_paginated(params).await?;

        Ok(PaginatedData {
            current: page.current,
            size: page.size,
            total: page.total,
            records: page
                .records
                .into_iter()
                .map(SysOperationLogOutput::from)
                .collect(),
        })
    }

    #[instrument(skip_all)]
    async fn export_operation_logs(
        &self,
        params: OperationLogExportRequest,
    ) -> Result<String, OperationLogError> {
        let records = self.operation_log_repo.find_for_export(params).await?;

        let rows = records
            .iter()
            .map(|record| {
                vec![
                    record.start_time.to_string(),
                    record.username.clone(),
                    record.domain.clone(),
                    normalize_module_name(record.module_name.clone()),
                    record.description.clone(),
                    record.method.clone(),
                    record.url.clone(),
                    record.ip.clone(),
                    record.duration.to_string(),
                    record.request_id.clone(),
                ]
            })
            .collect::<Vec<_>>();

        Ok(csv_helper::build(
            &[
                "操作时间",
                "操作人",
                "域",
                "模块",
                "描述",
                "方法",
                "URL",
                "IP",
                "耗时(ms)",
                "请求ID",
            ],
            &rows,
        ))
    }

    #[instrument(skip_all)]
    async fn handle_operation_log_event(
        &self,
        event: &OperationLogContext,
    ) -> Result<(), OperationLogError> {
        self.operation_log_repo.insert(event).await
    }
}

/// 操作日志事件监听器
#[instrument(skip(rx))]
pub async fn sys_operation_log_listener(
    mut rx: tokio::sync::mpsc::UnboundedReceiver<Box<dyn Any + Send>>,
) {
    let service = crate::admin::sys_operation_log_service::create_default_operation_log_service();

    while let Some(event) = rx.recv().await {
        if let Some(operation_log_context) = event.downcast_ref::<OperationLogContext>() {
            if let Err(e) = service
                .handle_operation_log_event(operation_log_context)
                .await
            {
                project_error!("Failed to handle operation log event: {:?}", e);
            }
        } else {
            project_error!("Received unknown event type in operation log listener");
        }
    }
}
