use axum::{Router, http::Method, routing::get};
use server_api::admin::{get_system_config, update_system_config};
use server_global::global::{RouteInfo, add_route};

pub struct AdminSystemConfigRouter;

impl AdminSystemConfigRouter {
    pub async fn init_system_config_router() -> Router {
        let base_path = "/admin/settings/system";
        let service_name = "AdminSystemConfigApi";

        let routes = vec![
            RouteInfo::new(base_path, Method::GET, service_name, "查看系统配置"),
            RouteInfo::new(base_path, Method::PUT, service_name, "保存系统配置"),
        ];

        for route in routes {
            add_route(route).await;
        }

        let router = Router::new().route("/", get(get_system_config).put(update_system_config));

        Router::new().nest(base_path, router)
    }
}
