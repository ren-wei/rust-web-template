//! 账号注销 API（7 天冻结期，可撤销）

use std::sync::Arc;

use axum::Extension;
use axum::http::HeaderMap;
use serde::{Deserialize, Serialize};
use server_core::web::{auth::User, error::AppError, res::Res, validator::ValidatedForm};
use server_service::app::account_service::{
    AccountDeletionStatusOutput, AppAccountDeletionService, RequestAccountDeletionInput,
    TAppAccountDeletionService,
};
use utoipa::ToSchema;
use validator::Validate;

#[derive(Debug, Deserialize, Validate, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct RequestAccountDeletionRequest {
    #[validate(length(min = 1, max = 128, message = "请输入登录密码"))]
    pub password: String,
    /// 必须为「注销账号」
    #[validate(length(min = 1, max = 16, message = "请输入注销确认文本"))]
    pub confirm_text: String,
    #[validate(length(max = 255, message = "注销原因最多 255 个字符"))]
    pub reason: Option<String>,
}

#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct AccountDeletionStatusApiResponse {
    pub data: Option<AccountDeletionStatusOutput>,
}

fn bearer_token(headers: &HeaderMap) -> String {
    headers
        .get("Authorization")
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.strip_prefix("Bearer "))
        .unwrap_or_default()
        .to_string()
}

#[utoipa::path(
    get,
    path = "/app/v1/account/delete/status",
    responses(
        (status = 200, description = "获取注销状态成功", body = AccountDeletionStatusApiResponse)
    ),
    summary = "查询账号注销状态",
    description = "`none` 未申请；`pending` 冻结中；`deleted` 已完成。冻结期内仍可登录并只读访问。",
    tag = "app/account"
)]
pub async fn get_deletion_status(
    Extension(user): Extension<User>,
    Extension(service): Extension<Arc<AppAccountDeletionService>>,
) -> Result<Res<AccountDeletionStatusOutput>, AppError> {
    let user_id = user.user_id().parse::<i32>()?;
    let status = service.status(user_id).await?;
    Ok(Res::new_data(status))
}

#[utoipa::path(
    post,
    path = "/app/v1/account/delete/request",
    request_body = RequestAccountDeletionRequest,
    responses(
        (status = 200, description = "注销申请已受理", body = AccountDeletionStatusApiResponse)
    ),
    summary = "申请注销账号",
    description = "校验密码与「注销账号」确认文本；进入 7 天冻结期，立即撤销公开链接、取消未完成任务并清理登录态。",
    tag = "app/account"
)]
pub async fn request_deletion(
    Extension(user): Extension<User>,
    Extension(service): Extension<Arc<AppAccountDeletionService>>,
    headers: HeaderMap,
    ValidatedForm(input): ValidatedForm<RequestAccountDeletionRequest>,
) -> Result<Res<AccountDeletionStatusOutput>, AppError> {
    let user_id = user.user_id().parse::<i32>()?;
    let status = service
        .request(
            user_id,
            RequestAccountDeletionInput {
                password: input.password,
                confirm_text: input.confirm_text,
                reason: input.reason,
                current_token: bearer_token(&headers),
            },
        )
        .await?;
    Ok(Res::new_data(status))
}

#[utoipa::path(
    post,
    path = "/app/v1/account/delete/cancel",
    responses(
        (status = 200, description = "注销已撤销", body = AccountDeletionStatusApiResponse)
    ),
    summary = "撤销注销申请",
    description = "冻结期内可撤销；清空生效时间并保留撤销时间供审计。已结束的链接与任务不会恢复。",
    tag = "app/account"
)]
pub async fn cancel_deletion(
    Extension(user): Extension<User>,
    Extension(service): Extension<Arc<AppAccountDeletionService>>,
) -> Result<Res<AccountDeletionStatusOutput>, AppError> {
    let user_id = user.user_id().parse::<i32>()?;
    let status = service.cancel(user_id).await?;
    Ok(Res::new_data(status))
}

#[derive(utoipa::OpenApi)]
#[openapi(
    paths(get_deletion_status, request_deletion, cancel_deletion),
    components(schemas(
        RequestAccountDeletionRequest,
        AccountDeletionStatusOutput,
        AccountDeletionStatusApiResponse
    )),
    tags((name = "app/account", description = "前台 - 账号注销"))
)]
pub struct AccountOpenApi;

#[allow(dead_code)]
pub fn openapi() -> utoipa::openapi::OpenApi {
    use utoipa::OpenApi;
    AccountOpenApi::openapi()
}
