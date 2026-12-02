use async_trait::async_trait;
use axum::{
    Form, Json,
    extract::{FromRequest, Query, Request, rejection::JsonRejection},
    http::{StatusCode, header::CONTENT_TYPE},
    response::{IntoResponse, Response},
};
use serde::de::DeserializeOwned;
use thiserror::Error;
use validator::{Validate, ValidationErrors};

use crate::web::res::Res;

/// 验证后的查询参数提取器
#[derive(Debug, Clone)]
pub struct ValidatedQuery<T>(pub T);

#[async_trait]
impl<S, T> FromRequest<S> for ValidatedQuery<T>
where
    T: DeserializeOwned + Validate + Send + Sync,
    S: Send + Sync,
{
    type Rejection = ValidationError;

    #[allow(clippy::manual_async_fn)]
    fn from_request(
        req: Request,
        _state: &S,
    ) -> impl std::future::Future<Output = Result<Self, Self::Rejection>> + Send {
        async move {
            let query = Query::<T>::try_from_uri(req.uri())
                .map_err(|e| ValidationError::QueryError(e.to_string()))?;
            let data = query.0;
            data.validate().map_err(ValidationError::from)?;
            Ok(ValidatedQuery(data))
        }
    }
}

#[derive(Debug, Error)]
pub enum ValidationError {
    #[error("无效的 JSON 数据：{0}")]
    JsonError(String),

    #[error("无效的表单数据")]
    FormError,

    #[error("无效的查询参数：{0}")]
    QueryError(String),

    #[error("参数校验失败：{0}")]
    Validation(#[from] ValidationErrors),

    #[error("请求数据缺失")]
    DataMissing,
}

#[derive(Debug, Clone)]
pub struct ValidatedForm<T>(pub T);

#[async_trait]
impl<S, T> FromRequest<S> for ValidatedForm<T>
where
    T: DeserializeOwned + Validate + Send + Sync,
    S: Send + Sync,
    Json<T>: FromRequest<S, Rejection = JsonRejection>,
    Form<T>: FromRequest<S>,
{
    type Rejection = ValidationError;

    #[allow(clippy::manual_async_fn)]
    fn from_request(
        req: Request,
        state: &S,
    ) -> impl std::future::Future<Output = Result<Self, Self::Rejection>> + Send {
        async move {
            let content_type = req
                .headers()
                .get(CONTENT_TYPE)
                .and_then(|value| value.to_str().ok());

            let data = match content_type {
                Some(ct) if ct.contains(mime::APPLICATION_JSON.as_ref()) => {
                    let Json(data) = Json::<T>::from_request(req, state)
                        .await
                        .map_err(|e| ValidationError::JsonError(e.to_string()))?;
                    data
                },
                Some(ct) if ct.contains(mime::APPLICATION_WWW_FORM_URLENCODED.as_ref()) => {
                    let Form(data) = Form::<T>::from_request(req, state)
                        .await
                        .map_err(|_| ValidationError::FormError)?;
                    data
                },
                _ => return Err(ValidationError::DataMissing),
            };

            data.validate().map_err(ValidationError::from)?;
            Ok(ValidatedForm(data))
        }
    }
}

impl IntoResponse for ValidationError {
    fn into_response(self) -> Response {
        let (status, error_message) = match self {
            ValidationError::JsonError(msg) => (StatusCode::BAD_REQUEST, msg),
            ValidationError::FormError => (StatusCode::BAD_REQUEST, "无效的表单数据".to_string()),
            ValidationError::QueryError(msg) => (StatusCode::BAD_REQUEST, msg),
            ValidationError::Validation(errors) => {
                let error_messages: Vec<String> = errors
                    .field_errors()
                    .into_values()
                    .flat_map(|field_errors| {
                        field_errors.iter().map(move |error| {
                            error
                                .message
                                .as_ref()
                                .map(|cow| cow.to_string())
                                .unwrap_or_else(|| "未知错误".to_string())
                        })
                    })
                    .collect();
                (StatusCode::BAD_REQUEST, error_messages.join("; "))
            },
            ValidationError::DataMissing => (StatusCode::BAD_REQUEST, "请求数据缺失".to_string()),
        };

        Res::<String>::new_error(status.as_u16(), &error_message).into_response()
    }
}
