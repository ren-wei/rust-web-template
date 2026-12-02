use axum::{
    Router,
    http::Method,
    routing::{delete, get, post, put},
};
use server_api::admin::{
    add_policies, create_user, delete_user, get_all_users, get_paginated_users, get_user,
    remove_policies, update_user,
};
use server_global::global::{RouteInfo, add_route};

pub struct SysUserRouter;

impl SysUserRouter {
    pub async fn init_user_router() -> Router {
        let base_path = "/admin/user";
        let service_name = "SysUserApi";

        let routes = vec![
            RouteInfo::new(
                &format!("{}/users", base_path),
                Method::GET,
                service_name,
                "获取所有用户",
            ),
            RouteInfo::new(base_path, Method::GET, service_name, "获取用户列表"),
            RouteInfo::new(base_path, Method::POST, service_name, "创建用户"),
            RouteInfo::new(
                &format!("{}/{}", base_path, "{id}"),
                Method::GET,
                service_name,
                "获取用户详情",
            ),
            RouteInfo::new(base_path, Method::PUT, service_name, "更新用户"),
            RouteInfo::new(
                &format!("{}/{}", base_path, "{id}"),
                Method::DELETE,
                service_name,
                "删除用户",
            ),
            RouteInfo::new(
                &format!("{}/add_policies", base_path),
                Method::GET,
                service_name,
                "添加用户策略",
            ),
            RouteInfo::new(
                &format!("{}/remove_policies", base_path),
                Method::GET,
                service_name,
                "删除用户策略",
            ),
        ];

        for route in routes {
            add_route(route).await;
        }

        let router = Router::new()
            .route("/users", get(get_all_users))
            .route("/", get(get_paginated_users))
            .route("/", post(create_user))
            .route("/{id}", get(get_user))
            .route("/", put(update_user))
            .route("/{id}", delete(delete_user))
            .route("/add_policies", get(add_policies))
            .route("/remove_policies", get(remove_policies));

        Router::new().nest(base_path, router)
    }
}
