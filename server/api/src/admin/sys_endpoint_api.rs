//! 系统接口端点 API

use std::sync::Arc;

use axum::{
    Extension,
    extract::{Path, Query},
};
use axum_casbin::{CasbinAxumLayer, casbin::MgmtApi};
use serde::{Deserialize, Serialize};
use server_core::web::{
    auth::User,
    error::AppError,
    page::{PageRequest, PaginatedData},
    res::Res,
};
use server_service::admin::{EndpointPageRequest, SysEndpointService, TEndpointService};

use crate::util::local_millis;

/// 端点列表查询
#[derive(Debug, Deserialize)]
pub struct ListEndpointsQuery {
    /// 当前页码，默认 1
    pub current: Option<u64>,
    /// 每页大小，默认 10
    pub size: Option<u64>,
    /// 搜索关键词
    pub keywords: Option<String>,
}

// ==================== 响应定义 ====================

/// 接口端点响应
#[derive(Debug, Serialize)]
pub struct SysEndpointResponse {
    /// 端点ID
    pub id: String,
    /// 路径
    pub path: String,
    /// HTTP方法
    pub method: String,
    /// 动作
    pub action: String,
    /// 资源
    pub resource: String,
    /// 控制器
    pub controller: String,
    /// 描述
    pub summary: Option<String>,
    /// 创建时间（毫秒时间戳）
    pub created_at: u64,
    /// 更新时间（毫秒时间戳）
    pub updated_at: Option<u64>,
}

impl From<server_model::entities::sys_endpoint::Model> for SysEndpointResponse {
    fn from(model: server_model::entities::sys_endpoint::Model) -> Self {
        Self {
            id: model.id,
            path: model.path,
            method: model.method,
            action: model.action,
            resource: model.resource,
            controller: model.controller,
            summary: model.summary,
            created_at: local_millis(model.created_at),
            updated_at: model.updated_at.map(local_millis),
        }
    }
}

/// 接口端点树节点响应
#[derive(Debug, Serialize)]
pub struct EndpointTreeResponse {
    /// 端点ID
    pub id: String,
    /// 路径
    pub path: String,
    /// HTTP方法
    pub method: String,
    /// 动作
    pub action: String,
    /// 资源
    pub resource: String,
    /// 控制器
    pub controller: String,
    /// 描述
    pub summary: Option<String>,
    /// 子节点
    pub children: Option<Vec<EndpointTreeResponse>>,
}

impl From<server_service::admin::EndpointTree> for EndpointTreeResponse {
    fn from(tree: server_service::admin::EndpointTree) -> Self {
        Self {
            id: tree.id,
            path: tree.path,
            method: tree.method,
            action: tree.action,
            resource: tree.resource,
            controller: tree.controller,
            summary: tree.summary,
            children: tree
                .children
                .map(|children| children.into_iter().map(Into::into).collect()),
        }
    }
}

/// 角色策略响应（casbin 策略的四个字段）
#[derive(Debug, Serialize)]
pub struct RolePolicyResponse {
    /// 角色编码
    pub v0: String,
    /// 域编码
    pub v1: String,
    /// 请求路径
    pub v2: String,
    /// 请求方法
    pub v3: String,
}

pub struct SysEndpointApi;

impl SysEndpointApi {
    /// 端点分页列表
    pub async fn get_paginated_endpoints(
        Query(query): Query<ListEndpointsQuery>,
        Extension(service): Extension<Arc<SysEndpointService>>,
    ) -> Result<Res<PaginatedData<SysEndpointResponse>>, AppError> {
        let data = service
            .find_paginated_endpoints(EndpointPageRequest {
                page_details: default_page(query.current, query.size),
                keywords: query.keywords,
            })
            .await?;

        Ok(Res::new_data(PaginatedData {
            current: data.current,
            size: data.size,
            total: data.total,
            records: data.records.into_iter().map(Into::into).collect(),
        }))
    }

    /// 角色已有权限
    pub async fn get_auth_endpoints(
        Path(role_code): Path<String>,
        Extension(user): Extension<User>,
        Extension(mut cache_enforcer): Extension<CasbinAxumLayer>,
    ) -> Result<Res<Vec<RolePolicyResponse>>, AppError> {
        let enforcer = cache_enforcer.get_enforcer();
        let enforcer_read = enforcer.read().await;

        let policies = enforcer_read.get_filtered_policy(0, vec![role_code, user.domain()]);

        let formatted_policies = policies
            .into_iter()
            .map(|policy| {
                let mut values = policy.into_iter();
                RolePolicyResponse {
                    v0: values.next().unwrap_or_default(),
                    v1: values.next().unwrap_or_default(),
                    v2: values.next().unwrap_or_default(),
                    v3: values.next().unwrap_or_default(),
                }
            })
            .collect();

        Ok(Res::new_data(formatted_policies))
    }

    /// 端点树
    pub async fn tree_endpoint(
        Extension(service): Extension<Arc<SysEndpointService>>,
    ) -> Result<Res<Vec<EndpointTreeResponse>>, AppError> {
        let trees = service.tree_endpoint().await?;

        Ok(Res::new_data(trees.into_iter().map(Into::into).collect()))
    }
}

fn default_page(current: Option<u64>, size: Option<u64>) -> PageRequest {
    PageRequest {
        current: current.unwrap_or(1),
        size: size.unwrap_or(10),
    }
}
