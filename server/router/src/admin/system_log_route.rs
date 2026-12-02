use axum::{Router, http::Method, routing::get};
use server_api::admin::SystemLogApi;
use server_global::global::{RouteInfo, add_route};

pub struct SystemLogRouter;

impl SystemLogRouter {
    pub async fn init_system_log_router() -> Router {
        let base_path = "/admin/system-log";
        let service_name = "SystemLogApi";

        let routes = vec![RouteInfo::new(
            base_path,
            Method::GET,
            service_name,
            "查询系统日志",
        )];

        for route in routes {
            add_route(route).await;
        }

        let router = Router::new().route("/", get(SystemLogApi::list_system_logs));

        Router::new().nest(base_path, router)
    }
}
