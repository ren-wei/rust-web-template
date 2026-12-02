//! 系统端点服务输出定义

use serde::Serialize;

/// 端点树节点
#[derive(Debug, Serialize, Clone)]
pub struct EndpointTree {
    pub id: String,
    pub path: String,
    pub method: String,
    pub action: String,
    pub resource: String,
    pub controller: String,
    pub summary: Option<String>,
    pub children: Option<Vec<EndpointTree>>,
}
