use std::{fmt::Debug, string::ToString};

use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde::{Serialize, Serializer};
use serde_json::Value;

use crate::web::page::PaginatedData;

/// 响应数据包装类型，支持泛型数据或 JSON Value
#[derive(Debug)]
pub enum ResData<T> {
    Typed(T),
    Json(Value),
    None,
}

impl<T: Serialize> Serialize for ResData<T> {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        match self {
            ResData::Typed(t) => t.serialize(serializer),
            ResData::Json(v) => v.serialize(serializer),
            ResData::None => Option::<T>::None.serialize(serializer),
        }
    }
}

#[derive(Debug, Serialize, Default)]
pub struct Res<T> {
    pub code: u16,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<T>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub extra: Option<Value>,
    pub msg: String,
    pub success: bool,
}

impl<T: Serialize> Res<T> {
    pub fn new_paginated(data: PaginatedData<T>) -> Res<PaginatedData<T>> {
        Res {
            code: StatusCode::OK.as_u16(),
            data: Some(data),
            extra: None,
            msg: "success".to_string(),
            success: true,
        }
    }

    pub fn new_success(data: T, msg: &str) -> Self {
        Self {
            code: StatusCode::OK.as_u16(),
            data: Some(data),
            extra: None,
            msg: msg.to_string(),
            success: true,
        }
    }

    pub fn new_error(code: u16, msg: &str) -> Self {
        Self {
            code,
            data: None,
            extra: None,
            msg: msg.to_string(),
            success: false,
        }
    }

    /// 创建带额外数据的错误响应
    pub fn new_error_with_extra(code: u16, msg: &str, extra: Value) -> Self {
        Self {
            code,
            data: None,
            extra: Some(extra),
            msg: msg.to_string(),
            success: false,
        }
    }

    pub fn new_message(msg: &str) -> Self {
        Self {
            code: StatusCode::OK.as_u16(),
            data: None,
            extra: None,
            msg: msg.to_string(),
            success: true,
        }
    }

    pub fn new_data(data: T) -> Self {
        Self {
            code: StatusCode::OK.as_u16(),
            data: Some(data),
            extra: None,
            msg: "success".to_string(),
            success: true,
        }
    }
}

impl<T> IntoResponse for Res<T>
where
    T: Serialize + Send + Sync + Debug + 'static,
{
    fn into_response(self) -> Response {
        let status_code = if self.success {
            StatusCode::OK
        } else {
            // 根据业务 code 映射到对应的 HTTP 状态码
            match self.code {
                400 => StatusCode::BAD_REQUEST,
                401 => StatusCode::UNAUTHORIZED,
                403 => StatusCode::FORBIDDEN,
                404 => StatusCode::NOT_FOUND,
                500 => StatusCode::INTERNAL_SERVER_ERROR,
                // 业务错误（code > 1000）返回 400 Bad Request
                code if code > 1000 => StatusCode::BAD_REQUEST,
                // 其他错误返回 500 Internal Server Error
                _ => StatusCode::INTERNAL_SERVER_ERROR,
            }
        };
        (status_code, Json(self)).into_response()
    }
}
