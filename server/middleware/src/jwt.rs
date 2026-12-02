use axum::{
    body::Body, extract::Request, http::StatusCode, middleware::Next, response::IntoResponse,
};
use axum_casbin::CasbinVals;
use headers::{Authorization, HeaderMapExt, authorization::Bearer};
use server_core::web::{auth::User, jwt::JwtUtils, res::Res};

/// 请求头里没有 Token：用户还没登录，不能提示「登录已过期」
const AUTH_REQUIRED_MESSAGE: &str = "请先登录";
/// Token 无效或已过期
const AUTH_EXPIRED_MESSAGE: &str = "登录已过期，请重新登录";

pub async fn jwt_auth_middleware(
    mut req: Request<Body>,
    next: Next,
    audience: &str,
) -> impl IntoResponse {
    let token = match req.headers().typed_get::<Authorization<Bearer>>() {
        Some(auth) => auth.token().to_string(),
        None => {
            return Res::<String>::new_error(
                StatusCode::UNAUTHORIZED.as_u16(),
                AUTH_REQUIRED_MESSAGE,
            )
            .into_response();
        },
    };

    match JwtUtils::validate_token(&token, audience).await {
        Ok(data) => {
            let claims = data.claims;
            let user = User::from(claims);
            let vals = CasbinVals {
                subject: user.subject(),
                domain: Option::from(user.domain()),
            };
            req.extensions_mut().insert(user);
            req.extensions_mut().insert(vals);
            next.run(req).await.into_response()
        },
        Err(err) => {
            let _ = err;
            Res::<String>::new_error(StatusCode::UNAUTHORIZED.as_u16(), AUTH_EXPIRED_MESSAGE)
                .into_response()
        },
    }
}
