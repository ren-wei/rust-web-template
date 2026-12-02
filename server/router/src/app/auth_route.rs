use axum::{
    http::Method,
    routing::{get, post, put},
};
use server_api::app::{
    change_password, get_user_info, login, logout, refresh_token, register, reset_password,
    send_verification_code, update_profile,
};

use crate::app::{AppRouteItem, TAppRoute};

pub struct AuthRouter;

impl TAppRoute<()> for AuthRouter {
    fn base_path(&self) -> &'static str {
        "/app/v1/auth"
    }

    fn service_name(&self) -> &'static str {
        "AuthApi"
    }

    fn routes(&self) -> Vec<AppRouteItem<()>> {
        vec![
            AppRouteItem {
                path: "/register",
                summary: "用户注册",
                method: Method::POST,
                method_router: post(register),
                public: true,
            },
            AppRouteItem {
                path: "/login",
                summary: "用户登录",
                method: Method::POST,
                method_router: post(login),
                public: true,
            },
            AppRouteItem {
                path: "/refresh",
                summary: "刷新 Token",
                method: Method::POST,
                method_router: post(refresh_token),
                // 访问令牌过期后正是靠它换新令牌，因此不能再要求旧的访问令牌有效
                public: true,
            },
            AppRouteItem {
                path: "/logout",
                summary: "退出登录",
                method: Method::POST,
                method_router: post(logout),
                public: false,
            },
            AppRouteItem {
                path: "/reset-password",
                summary: "重置密码",
                method: Method::POST,
                method_router: post(reset_password),
                public: true,
            },
            AppRouteItem {
                path: "/change-password",
                summary: "修改密码",
                method: Method::POST,
                method_router: post(change_password),
                public: false,
            },
            AppRouteItem {
                path: "/user-info",
                summary: "获取用户信息",
                method: Method::GET,
                method_router: get(get_user_info),
                public: false,
            },
            AppRouteItem {
                path: "/profile",
                summary: "更新个人资料",
                method: Method::PUT,
                method_router: put(update_profile),
                public: false,
            },
            AppRouteItem {
                path: "/send-verification-code",
                summary: "发送验证码",
                method: Method::POST,
                method_router: post(send_verification_code),
                public: true,
            },
        ]
    }
}
