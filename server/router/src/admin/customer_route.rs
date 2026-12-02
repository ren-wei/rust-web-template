use axum::{
    Router,
    http::Method,
    routing::{get, put},
};
use server_api::admin::{get_customer, list_customers, update_customer_status};
use server_global::global::{RouteInfo, add_route};

pub struct CustomerRouter;

impl CustomerRouter {
    pub async fn init_customer_router() -> Router {
        let base_path = "/admin/customer";
        let service_name = "CustomerApi";

        let routes = vec![
            RouteInfo::new(base_path, Method::GET, service_name, "用户分页列表"),
            RouteInfo::new(
                &format!("{}/{}", base_path, "{id}"),
                Method::GET,
                service_name,
                "用户详情",
            ),
            RouteInfo::new(
                &format!("{}/{}", base_path, "{id}/status"),
                Method::PUT,
                service_name,
                "启用/禁用用户",
            ),
        ];

        for route in routes {
            add_route(route).await;
        }

        let router = Router::new()
            .route("/", get(list_customers))
            .route("/{id}", get(get_customer))
            .route("/{id}/status", put(update_customer_status));

        Router::new().nest(base_path, router)
    }
}
