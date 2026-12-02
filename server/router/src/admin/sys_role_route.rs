use axum::{
    Router,
    http::Method,
    routing::{delete, get, post, put},
};
use server_api::admin::{create_role, delete_role, get_paginated_roles, get_role, update_role};
use server_global::global::{RouteInfo, add_route};

pub struct SysRoleRouter;

impl SysRoleRouter {
    pub async fn init_role_router() -> Router {
        let base_path = "/admin/role";
        let service_name = "SysRoleApi";

        let routes = vec![
            RouteInfo::new(base_path, Method::GET, service_name, "获取角色列表"),
            RouteInfo::new(base_path, Method::POST, service_name, "创建角色"),
            RouteInfo::new(
                &format!("{}/{}", base_path, "{id}"),
                Method::GET,
                service_name,
                "获取角色详情",
            ),
            RouteInfo::new(base_path, Method::PUT, service_name, "更新角色"),
            RouteInfo::new(
                &format!("{}/{}", base_path, "{id}"),
                Method::DELETE,
                service_name,
                "删除角色",
            ),
        ];

        for route in routes {
            add_route(route).await;
        }

        let router = Router::new()
            .route("/", get(get_paginated_roles))
            .route("/", post(create_role))
            .route("/{id}", get(get_role))
            .route("/", put(update_role))
            .route("/{id}", delete(delete_role));

        Router::new().nest(base_path, router)
    }
}
