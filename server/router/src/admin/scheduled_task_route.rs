use axum::{Router, http::Method, routing::get};
use server_api::admin::list_scheduled_task_records;
use server_global::global::{RouteInfo, add_route};

pub struct ScheduledTaskRouter;

impl ScheduledTaskRouter {
    pub async fn init_scheduled_task_router() -> Router {
        let base_path = "/admin/scheduled-task";
        let records_path = "/admin/scheduled-task/records";

        add_route(RouteInfo::new(
            records_path,
            Method::GET,
            "ScheduledTaskRecordApi",
            "定时任务执行记录分页列表",
        ))
        .await;

        let router = Router::new().route("/records", get(list_scheduled_task_records));
        Router::new().nest(base_path, router)
    }
}
