pub use account_route::AccountRouter;
pub use auth_route::AuthRouter;
use axum::{Router, http::Method, routing::MethodRouter};
use server_global::global::{RouteInfo, add_route};

mod account_route;
mod auth_route;

pub trait TAppRoute<S: Clone + Send + Sync + 'static> {
    fn base_path(&self) -> &'static str;
    fn service_name(&self) -> &'static str;
    fn routes(&self) -> Vec<AppRouteItem<S>>;
}

pub struct AppRouteItem<S: Clone + Send + Sync + 'static> {
    path: &'static str,
    summary: &'static str,
    method: Method,
    method_router: MethodRouter<S>,
    public: bool,
}

pub fn init_public_router<T, S>(route: &T) -> Router<S>
where
    T: TAppRoute<S>,
    S: Clone + Send + Sync + 'static,
{
    let mut router = Router::new();
    for item in route.routes().iter().filter(|item| item.public) {
        router = router.route(item.path, item.method_router.clone());
    }
    Router::new().nest(route.base_path(), router)
}

pub fn init_protected_router<T, S>(route: &T) -> Router<S>
where
    T: TAppRoute<S>,
    S: Clone + Send + Sync + 'static,
{
    let mut router = Router::new();
    for item in route.routes().iter().filter(|item| !item.public) {
        router = router.route(item.path, item.method_router.clone());
    }
    Router::new().nest(route.base_path(), router)
}

pub async fn register_routes<T, S>(route: T)
where
    T: TAppRoute<S>,
    S: Clone + Send + Sync + 'static,
{
    for item in route.routes() {
        add_route(RouteInfo::new(
            item.path,
            item.method.clone(),
            route.service_name(),
            item.summary,
        ))
        .await;
    }
}
