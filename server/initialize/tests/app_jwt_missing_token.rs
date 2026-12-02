#[cfg(test)]
mod tests {
    use axum::{
        Router,
        body::Body,
        http::{Request, StatusCode},
        routing::get,
    };
    use server_core::web::{auth::User, res::Res};
    use server_middleware::app_jwt_auth_middleware;
    use tower::ServiceExt;

    async fn user_info_handler(user: User) -> Res<User> {
        Res::new_data(user)
    }

    /// 未携带 Token 属于「还没登录」，不能提示「登录已过期」
    #[tokio::test]
    async fn test_missing_token_message() {
        let app = Router::new()
            .route("/user-info", get(user_info_handler))
            .layer(axum::middleware::from_fn(app_jwt_auth_middleware));

        let request = Request::builder()
            .uri("/user-info")
            .body(Body::empty())
            .unwrap();

        let response = app.oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);

        let body_bytes = axum::body::to_bytes(response.into_body(), 1000)
            .await
            .unwrap();
        let body_str = String::from_utf8(body_bytes.to_vec()).unwrap();
        assert!(body_str.contains("请先登录"), "unexpected body: {body_str}");
    }
}
