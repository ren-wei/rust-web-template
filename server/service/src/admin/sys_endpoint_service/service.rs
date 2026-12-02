//! 系统端点服务实现
//! 使用依赖注入模式，通过端口抽象外部依赖

use std::collections::BTreeMap;
use std::sync::Arc;

use async_trait::async_trait;
use server_core::web::page::PaginatedData;
use server_global::project_info;
use server_model::entities::sys_endpoint::Model as SysEndpointModel;
use tracing::instrument;

use super::errors::EndpointError;
use super::input::EndpointPageRequest;
use super::output::EndpointTree;
use super::ports::SysEndpointRepositoryPort;

/// 系统端点服务 Trait
#[async_trait]
pub trait TEndpointService: Send + Sync {
    /// 同步端点（新增、更新、清理已移除的端点）
    async fn sync_endpoints(&self, endpoints: Vec<SysEndpointModel>) -> Result<(), EndpointError>;

    /// 分页查询端点
    async fn find_paginated_endpoints(
        &self,
        params: EndpointPageRequest,
    ) -> Result<PaginatedData<SysEndpointModel>, EndpointError>;

    /// 按控制器聚合端点树
    async fn tree_endpoint(&self) -> Result<Vec<EndpointTree>, EndpointError>;
}

/// 依赖注入的系统端点服务
#[derive(Clone)]
pub struct SysEndpointService {
    endpoint_repo: Arc<dyn SysEndpointRepositoryPort>,
}

impl SysEndpointService {
    /// 创建新的系统端点服务实例
    pub fn new(endpoint_repo: Box<dyn SysEndpointRepositoryPort>) -> Self {
        Self {
            endpoint_repo: Arc::from(endpoint_repo),
        }
    }

    /// 将端点列表按控制器聚合为树
    fn create_endpoint_tree(&self, endpoints: &[SysEndpointModel]) -> Vec<EndpointTree> {
        let mut controller_map: BTreeMap<String, EndpointTree> = BTreeMap::new();

        for endpoint in endpoints {
            let controller = endpoint.controller.clone();

            let controller_node =
                controller_map
                    .entry(controller.clone())
                    .or_insert(EndpointTree {
                        id: format!("controller-{}", controller),
                        path: String::new(),
                        method: String::new(),
                        action: String::new(),
                        resource: String::new(),
                        controller: controller.clone(),
                        summary: None,
                        children: Some(Vec::new()),
                    });

            if let Some(children) = &mut controller_node.children {
                children.push(EndpointTree {
                    id: endpoint.id.to_string(),
                    path: endpoint.path.clone(),
                    method: endpoint.method.clone(),
                    action: endpoint.action.clone(),
                    resource: endpoint.resource.clone(),
                    controller: endpoint.controller.clone(),
                    summary: endpoint.summary.clone(),
                    children: Some(Vec::new()),
                });
            }
        }

        controller_map.into_values().collect()
    }
}

#[async_trait]
impl TEndpointService for SysEndpointService {
    #[instrument(skip_all)]
    async fn sync_endpoints(
        &self,
        new_endpoints: Vec<SysEndpointModel>,
    ) -> Result<(), EndpointError> {
        let existing_endpoints = self.endpoint_repo.find_all().await?;

        // 批量更新和插入新的端点
        self.endpoint_repo
            .upsert_many(new_endpoints.clone())
            .await?;

        // 只有在数据库中已经存在端点的情况下才执行删除操作
        if !existing_endpoints.is_empty() {
            // 找出需要删除的端点
            let endpoints_to_remove: Vec<String> = existing_endpoints
                .iter()
                .filter(|existing_endpoint| {
                    !new_endpoints.iter().any(|e| {
                        e.path == existing_endpoint.path && e.method == existing_endpoint.method
                    })
                })
                .map(|endpoint| endpoint.id.clone())
                .collect();

            // 批量删除不再存在的端点
            if !endpoints_to_remove.is_empty() {
                self.endpoint_repo
                    .remove_by_ids(endpoints_to_remove)
                    .await?;
            }
        }

        project_info!("Endpoint sync completed: new_count={}", new_endpoints.len());

        Ok(())
    }

    #[instrument(skip_all)]
    async fn find_paginated_endpoints(
        &self,
        params: EndpointPageRequest,
    ) -> Result<PaginatedData<SysEndpointModel>, EndpointError> {
        self.endpoint_repo.find_paginated(params).await
    }

    #[instrument(skip_all)]
    async fn tree_endpoint(&self) -> Result<Vec<EndpointTree>, EndpointError> {
        let endpoints = self.endpoint_repo.find_all().await?;
        Ok(self.create_endpoint_tree(&endpoints))
    }
}
