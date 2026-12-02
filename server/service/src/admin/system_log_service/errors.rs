//! 系统日志服务错误定义
//!
//! 错误文本会直接返回给前端，因此只给结论；具体原因（stderr、超时、白名单未命中等）
//! 由调用点用 `project_error!` 记录到服务日志。

use server_core::web::error::{ApiError, AppError};
use thiserror::Error;

/// 系统日志服务错误
#[derive(Error, Debug)]
pub enum SystemLogError {
    /// 当前环境未开启系统日志查看（配置缺失或单元白名单为空）
    #[error("当前环境未开启系统日志查看")]
    Disabled,
    /// 查询参数不合法
    #[error("查询参数不合法")]
    InvalidArgument,
    /// 请求的单元不在白名单内
    #[error("不允许查看该服务单元")]
    UnitNotAllowed,
    /// 服务器缺少 journalctl（非 systemd 环境）
    #[error("服务器暂不支持查看系统日志")]
    Unavailable,
    /// journalctl 执行失败
    #[error("系统日志查询失败")]
    CommandFailed,
    /// journalctl 执行超时
    #[error("系统日志查询超时，请缩小时间范围或减少行数")]
    Timeout,
}

impl ApiError for SystemLogError {
    fn code(&self) -> u16 {
        match self {
            SystemLogError::Disabled => 1990,
            SystemLogError::InvalidArgument => 1991,
            SystemLogError::UnitNotAllowed => 1992,
            SystemLogError::Unavailable => 1993,
            SystemLogError::CommandFailed => 1994,
            SystemLogError::Timeout => 1995,
        }
    }

    fn message(&self) -> String {
        format!("{}", self)
    }
}

impl From<SystemLogError> for AppError {
    fn from(err: SystemLogError) -> Self {
        AppError::new(err.code(), err.message())
    }
}
