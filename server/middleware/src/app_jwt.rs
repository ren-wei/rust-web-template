use axum::{
    body::Body,
    extract::Request,
    http::{Method, StatusCode},
    middleware::Next,
    response::IntoResponse,
};
use headers::{Authorization, HeaderMapExt, authorization::Bearer};
use redis::AsyncCommands;
use sea_orm::EntityTrait;
use server_constant::definition::Audience;
use server_core::web::{
    auth::User,
    jwt::{JwtUtils, token_blacklist_key},
    presence::{USER_PRESENCE_TTL_SECONDS, user_presence_key, user_presence_value},
    res::Res,
};
use server_global::{global, project_warn};
use server_model::entities::prelude::TbUser;
use std::time::SystemTime;

/// 请求头里没有 Token：用户还没登录，不能提示「登录已过期」
const AUTH_REQUIRED_MESSAGE: &str = "请先登录";
/// Token 无效或已过期
const AUTH_EXPIRED_MESSAGE: &str = "登录已过期，请重新登录";
/// 注销冻结期只允许读、撤销注销与退出登录
const ACCOUNT_FROZEN_MESSAGE: &str = "账号注销申请中，当前仅可查看或撤销注销";
const ACCOUNT_FROZEN_CODE: u16 = 2018;

/// 访问令牌是否已进入黑名单。
///
/// Redis 不可用时放行：登录态校验已经通过，不能因为缓存故障把所有用户挡在门外。
async fn is_token_blacklisted(token: &str) -> bool {
    let Some(client) = global::get_redis_conn().await else {
        return false;
    };
    let Ok(mut conn) = client.get_multiplexed_async_connection().await else {
        project_warn!("Failed to check token blacklist: Redis unavailable, allowing request");
        return false;
    };

    match conn.exists::<_, bool>(token_blacklist_key(token)).await {
        Ok(value) => value,
        Err(err) => {
            project_warn!(
                "Failed to check token blacklist, allowing request: err={}",
                err
            );
            false
        },
    }
}

/// 刷新用户在线心跳：`user_presence:{user_id}`，5 分钟过期。
///
/// 每个校验通过的带 Token 请求都会刷新，因此后台可以用「键还在」判定「最近 5 分钟有活动」。
/// Redis 不可用时只跳过心跳，不影响请求本身（与黑名单检查一样 fail-open）。
async fn touch_user_presence(user_id: i32) {
    let Some(client) = global::get_redis_conn().await else {
        return;
    };
    let Ok(mut conn) = client.get_multiplexed_async_connection().await else {
        project_warn!("Failed to refresh user presence: Redis unavailable, skipping");
        return;
    };

    if let Err(err) = conn
        .set_ex::<_, _, ()>(
            user_presence_key(user_id),
            user_presence_value(SystemTime::now()),
            USER_PRESENCE_TTL_SECONDS,
        )
        .await
    {
        project_warn!(
            "Failed to refresh user presence: user_id={}, err={}",
            user_id,
            err
        );
    }
}

/// 用户是否处于注销冻结期（已申请、尚未完成注销）。
///
/// 这是全站写操作的最后一道闸：客户端不可信，所有非只读接口都按库里的状态判断。
/// 数据库异常时 fail-open，避免一次查询故障让全站不可写。
async fn is_account_frozen(user_id: i32) -> bool {
    let Some(db) = global::get_admin_db() else {
        return false;
    };

    match TbUser::find_by_id(user_id).one(db).await {
        Ok(Some(user)) => {
            user.deletion_effective_at.is_some() && user.deletion_completed_at.is_none()
        },
        Ok(None) => false,
        Err(err) => {
            project_warn!(
                "Failed to check account deletion freeze status, allowing request: user_id={}, err={}",
                user_id,
                err
            );
            false
        },
    }
}

fn is_freeze_exempt(method: &Method, path: &str) -> bool {
    *method == Method::GET
        || *method == Method::HEAD
        || *method == Method::OPTIONS
        || path == "/app/v1/auth/logout"
        || path == "/app/v1/account/delete/cancel"
}

/// APP JWT 认证中间件
///
/// 验证请求中的 JWT Token，并将用户信息注入到请求扩展中
pub async fn app_jwt_auth_middleware(mut req: Request<Body>, next: Next) -> impl IntoResponse {
    // 从请求头中提取 Token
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

    if is_token_blacklisted(&token).await {
        return Res::<String>::new_error(StatusCode::UNAUTHORIZED.as_u16(), AUTH_EXPIRED_MESSAGE)
            .into_response();
    }

    // 验证 Token，使用 MobileApp 作为受众
    match JwtUtils::validate_token(&token, Audience::MobileApp.as_str()).await {
        Ok(data) => {
            let claims = data.claims;
            let user = User::from(claims);

            let path = req.uri().path().to_string();
            let method = req.method().clone();
            if let Ok(user_id) = user.user_id().parse::<i32>() {
                touch_user_presence(user_id).await;
                if !is_freeze_exempt(&method, &path) && is_account_frozen(user_id).await {
                    return Res::<String>::new_error(ACCOUNT_FROZEN_CODE, ACCOUNT_FROZEN_MESSAGE)
                        .into_response();
                }
            }

            req.extensions_mut().insert(user);
            next.run(req).await.into_response()
        },
        Err(err) => {
            let _ = err;
            Res::<String>::new_error(StatusCode::UNAUTHORIZED.as_u16(), AUTH_EXPIRED_MESSAGE)
                .into_response()
        },
    }
}

/// 可选的 APP JWT 认证中间件
///
/// 如果提供了 Token 则验证，否则继续处理请求
/// 适用于某些接口既支持认证访问又支持匿名访问的场景
pub async fn app_jwt_auth_optional_middleware(
    mut req: Request<Body>,
    next: Next,
) -> impl IntoResponse {
    // 尝试从请求头中提取 Token
    if let Some(auth) = req.headers().typed_get::<Authorization<Bearer>>() {
        let token = auth.token().to_string();

        // 已注销设备留下的访问令牌按匿名处理，不向上游暴露「这个 token 曾经有效」
        if !is_token_blacklisted(&token).await
            && let Ok(data) = JwtUtils::validate_token(&token, Audience::MobileApp.as_str()).await
        {
            let claims = data.claims;
            let user = User::from(claims);
            if let Ok(user_id) = user.user_id().parse::<i32>() {
                touch_user_presence(user_id).await;
            }
            req.extensions_mut().insert(user);
        }
    }

    next.run(req).await.into_response()
}
