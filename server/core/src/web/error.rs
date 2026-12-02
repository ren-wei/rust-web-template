use std::{fmt::Display, num::ParseIntError};

use axum::response::{IntoResponse, Response};
use mongodb::error::{Error as MongoError, ErrorKind};
use redis::RedisError;
use sea_orm::DbErr;

use crate::web::{jwt::JwtError, res::Res};

pub trait ApiError {
    fn code(&self) -> u16;
    fn message(&self) -> String;
}

use serde_json::Value;

#[derive(Debug)]
pub struct AppError {
    pub code: u16,
    pub message: String,
    pub data: Option<Value>,
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        match self.data {
            Some(extra) => Res::<()>::new_error_with_extra(self.code, self.message.as_str(), extra)
                .into_response(),
            None => Res::<()>::new_error(self.code, self.message.as_str()).into_response(),
        }
    }
}

impl ApiError for AppError {
    fn code(&self) -> u16 {
        self.code
    }

    fn message(&self) -> String {
        self.message.to_string()
    }
}

impl Display for AppError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.message)
    }
}

impl ApiError for DbErr {
    fn code(&self) -> u16 {
        match self {
            DbErr::ConnectionAcquire(_) => 503, // 服务不可用
            DbErr::TryIntoErr { .. } => 400,    // 请求参数错误
            DbErr::Conn(_) => 500,              // 服务器内部错误
            DbErr::Exec(_) => 500,              // 执行错误
            DbErr::Query(_) => 500,             // 查询错误
            DbErr::ConvertFromU64(_) => 400,    // 请求参数错误
            DbErr::UnpackInsertId => 500,       // 服务器内部错误
            DbErr::UpdateGetPrimaryKey => 500,  // 更新错误
            DbErr::RecordNotFound(_) => 404,    // 未找到记录
            DbErr::AttrNotSet(_) => 400,        // 请求参数错误
            DbErr::Custom(_) => 500,            // 自定义错误
            DbErr::Type(_) => 400,              // 类型错误
            DbErr::Json(_) => 400,              // JSON解析错误
            DbErr::Migration(_) => 500,         // 迁移错误
            DbErr::RecordNotInserted => 400,    // 记录未插入
            DbErr::RecordNotUpdated => 404,     // 记录未更新
        }
    }

    fn message(&self) -> String {
        format!("{}", self)
    }
}

impl From<DbErr> for AppError {
    fn from(err: DbErr) -> Self {
        AppError {
            code: err.code(),
            message: err.message(),
            data: None,
        }
    }
}

impl From<JwtError> for AppError {
    fn from(err: JwtError) -> Self {
        AppError {
            code: 400,
            message: err.to_string(),
            data: None,
        }
    }
}

impl From<RedisError> for AppError {
    fn from(err: RedisError) -> Self {
        use redis::ErrorKind;
        let code = match err.kind() {
            ErrorKind::ResponseError => 500,        // Redis响应错误
            ErrorKind::AuthenticationFailed => 401, // 认证失败
            ErrorKind::TypeError => 400,            // 类型错误
            ErrorKind::ExecAbortError => 500,       // 执行中止
            ErrorKind::BusyLoadingError => 503,     // Redis正在加载
            ErrorKind::InvalidClientConfig => 400,  // 客户端配置错误
            ErrorKind::IoError => 503,              // IO错误，可能是网络问题
            ErrorKind::ExtensionError => 500,       // 扩展错误
            _ => 500,                               // 其他错误
        };

        let message = if let Some(redis_code) = err.code() {
            format!("[{}] {}", redis_code, err)
        } else {
            format!("{}", err)
        };

        AppError {
            code,
            message,
            data: None,
        }
    }
}

impl From<MongoError> for AppError {
    fn from(err: MongoError) -> Self {
        let code = match *err.kind {
            ErrorKind::Authentication { .. } => 401,        // 认证错误
            ErrorKind::InvalidArgument { .. } => 400,       // 参数错误
            ErrorKind::DnsResolve { .. } => 503,            // DNS解析错误
            ErrorKind::ConnectionPoolCleared { .. } => 503, // 连接池错误
            ErrorKind::Io(_) => 503,                        // IO错误
            ErrorKind::Command(_) => 400,                   // 命令执行错误
            ErrorKind::Write(_) => 500,                     // 写入错误
            ErrorKind::ServerSelection { .. } => 503,       // 服务器选择错误
            ErrorKind::Transaction { .. } => 500,           // 事务错误
            ErrorKind::Internal { .. } => 500,              // 内部错误
            ErrorKind::BsonDeserialization(_) => 400,       // BSON反序列化错误
            ErrorKind::BsonSerialization(_) => 400,         // BSON序列化错误
            ErrorKind::InvalidResponse { .. } => 500,       // 无效响应
            ErrorKind::IncompatibleServer { .. } => 503,    // 服务器不兼容
            ErrorKind::SessionsNotSupported => 503,         // 不支持会话
            ErrorKind::InvalidTlsConfig { .. } => 500,      // TLS配置错误
            ErrorKind::MissingResumeToken => 500,           // 缺少恢复令牌
            ErrorKind::GridFs(_) => 500,                    // GridFS错误
            ErrorKind::Custom(_) => 500,                    // 自定义错误
            ErrorKind::Shutdown => 503,                     // 关闭错误
            _ => 500,                                       // 其他未知错误
        };

        AppError {
            code,
            message: err.to_string(),
            data: None,
        }
    }
}

impl From<ParseIntError> for AppError {
    fn from(_: ParseIntError) -> Self {
        AppError {
            code: 400,
            message: "无效的整数格式".to_string(),
            data: None,
        }
    }
}

impl AppError {
    /// 创建新的 AppError
    pub fn new(code: u16, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
            data: None,
        }
    }

    /// 创建409冲突错误
    pub fn conflict(message: impl Into<String>) -> Self {
        Self {
            code: 409,
            message: message.into(),
            data: None,
        }
    }

    /// 创建带数据的错误
    pub fn with_data(code: u16, message: impl Into<String>, data: Value) -> Self {
        Self {
            code,
            message: message.into(),
            data: Some(data),
        }
    }
}
