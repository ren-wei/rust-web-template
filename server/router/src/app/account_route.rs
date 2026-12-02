use axum::{
    http::Method,
    routing::{get, post},
};
use server_api::app::{cancel_deletion, get_deletion_status, request_deletion};

use crate::app::{AppRouteItem, TAppRoute};

pub struct AccountRouter;

impl TAppRoute<()> for AccountRouter {
    fn base_path(&self) -> &'static str {
        "/app/v1/account/delete"
    }

    fn service_name(&self) -> &'static str {
        "AccountApi"
    }

    fn routes(&self) -> Vec<AppRouteItem<()>> {
        vec![
            AppRouteItem {
                path: "/status",
                summary: "查询账号注销状态",
                method: Method::GET,
                method_router: get(get_deletion_status),
                public: false,
            },
            AppRouteItem {
                path: "/request",
                summary: "申请注销账号",
                method: Method::POST,
                method_router: post(request_deletion),
                public: false,
            },
            AppRouteItem {
                path: "/cancel",
                summary: "撤销注销申请",
                method: Method::POST,
                method_router: post(cancel_deletion),
                public: false,
            },
        ]
    }
}
