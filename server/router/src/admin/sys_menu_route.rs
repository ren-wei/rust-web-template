use axum::{
    Router,
    http::Method,
    routing::{get, put},
};
use server_api::admin::SysMenuApi;
use server_global::global::{RouteInfo, add_route};

pub struct SysMenuRouter;

impl SysMenuRouter {
    pub async fn init_menu_router() -> Router {
        let router =
            Router::new().route("/getConstantRoutes", get(SysMenuApi::get_constant_routes));
        Router::new().nest("/admin/route", router)
    }

    pub async fn init_protected_menu_router() -> Router {
        let base_path = "/admin/route";
        let service_name = "SysMenuApi";

        let routes = vec![
            RouteInfo::new(
                &format!("{}/tree", base_path),
                Method::GET,
                service_name,
                "获取菜单树",
            ),
            RouteInfo::new(base_path, Method::GET, service_name, "获取菜单列表"),
            RouteInfo::new(
                &format!("{}/{}", base_path, "{id}"),
                Method::GET,
                service_name,
                "获取菜单详情",
            ),
            RouteInfo::new(base_path, Method::PUT, service_name, "更新菜单"),
            RouteInfo::new(
                &format!("{}/{}/{}", base_path, "auth-route", "{roleId}"),
                Method::GET,
                service_name,
                "获取角色菜单",
            ),
        ];

        for route in routes {
            add_route(route).await;
        }

        let router = Router::new()
            .route("/tree", get(SysMenuApi::tree_menu))
            .route("/", get(SysMenuApi::get_menu_list))
            .route("/{id}", get(SysMenuApi::get_menu))
            .route("/", put(SysMenuApi::update_menu))
            .route("/auth-route/{roleId}", get(SysMenuApi::get_auth_routes));

        Router::new().nest(base_path, router)
    }
}
