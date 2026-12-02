use axum::{
    Router,
    http::Method,
    routing::{delete, get, post, put},
};
use server_api::admin::{
    create_domain, delete_domain, get_domain, get_paginated_domains, update_domain,
};
use server_global::global::{RouteInfo, add_route};

pub struct SysDomainRouter;

impl SysDomainRouter {
    pub async fn init_domain_router() -> Router {
        let base_path = "/admin/domain";
        let service_name = "SysDomainApi";

        let routes = vec![
            RouteInfo::new(base_path, Method::GET, service_name, "获取域名列表"),
            RouteInfo::new(base_path, Method::POST, service_name, "创建域名"),
            RouteInfo::new(
                &format!("{}/{}", base_path, "{id}"),
                Method::GET,
                service_name,
                "获取域名详情",
            ),
            RouteInfo::new(base_path, Method::PUT, service_name, "更新域名"),
            RouteInfo::new(
                &format!("{}/{}", base_path, "{id}"),
                Method::DELETE,
                service_name,
                "删除域名",
            ),
        ];

        for route in routes {
            add_route(route).await;
        }

        let router = Router::new()
            .route("/", get(get_paginated_domains))
            .route("/", post(create_domain))
            .route("/{id}", get(get_domain))
            .route("/", put(update_domain))
            .route("/{id}", delete(delete_domain));

        Router::new().nest(base_path, router)
    }
}
