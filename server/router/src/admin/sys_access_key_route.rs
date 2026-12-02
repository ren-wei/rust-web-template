use axum::{
    Router,
    http::Method,
    routing::{delete, get, post},
};
use server_api::admin::{create_access_key, delete_access_key, get_paginated_access_keys};
use server_global::global::{RouteInfo, add_route};

pub struct SysAccessKeyRouter;

impl SysAccessKeyRouter {
    pub async fn init_access_key_router() -> Router {
        let base_path = "/admin/access-key";
        let service_name = "SysAccessKeyApi";

        let routes = vec![
            RouteInfo::new(base_path, Method::GET, service_name, "获取访问密钥列表"),
            RouteInfo::new(base_path, Method::POST, service_name, "创建访问密钥"),
            RouteInfo::new(
                &format!("{}/{}", base_path, "{id}"),
                Method::DELETE,
                service_name,
                "删除访问密钥",
            ),
        ];

        for route in routes {
            add_route(route).await;
        }

        let router = Router::new()
            .route("/", get(get_paginated_access_keys))
            .route("/", post(create_access_key))
            .route("/{id}", delete(delete_access_key));

        Router::new().nest(base_path, router)
    }
}
