use axum::{Router, http::Method, routing::get};
use server_api::admin::{get_dashboard_realtime, get_dashboard_stats};
use server_global::global::{RouteInfo, add_route};

pub struct AdminDashboardRouter;

impl AdminDashboardRouter {
    pub async fn init_dashboard_router() -> Router {
        let base_path = "/admin/dashboard";
        let routes = [
            RouteInfo::new(
                "/admin/dashboard/stats",
                Method::GET,
                "DashboardApi",
                "获取系统概览统计",
            ),
            RouteInfo::new(
                "/admin/dashboard/realtime",
                Method::GET,
                "DashboardApi",
                "获取系统实时健康状态",
            ),
        ];

        for route in routes {
            add_route(route).await;
        }

        Router::new().nest(
            base_path,
            Router::new()
                .route("/stats", get(get_dashboard_stats))
                .route("/realtime", get(get_dashboard_realtime)),
        )
    }
}
