//! 对象存储错误定义

use aws_sdk_s3::{error::SdkError, presigning::PresigningConfigError};
use thiserror::Error;

/// 对象存储（OSS/S3）错误类型
#[derive(Error, Debug)]
pub enum OssError {
    #[error("OSS配置错误")]
    ConfigError,
    #[error("OSS客户端未初始化")]
    ClientNotInitialized,
    #[error("OSS操作失败: {0}")]
    OperationFailed(String),
    #[error("分片上传不存在: {upload_id}")]
    NoSuchUpload { upload_id: String },
    #[error("OSS对象已存在")]
    ObjectAlreadyExists,
    #[error("CDN 鉴权配置错误: {0}")]
    InvalidCdnAuth(String),
}

impl<E, R> From<SdkError<R, E>> for OssError
where
    E: std::fmt::Debug,
    R: std::fmt::Debug,
{
    fn from(err: SdkError<R, E>) -> Self {
        OssError::OperationFailed(err.to_string())
    }
}

impl From<PresigningConfigError> for OssError {
    fn from(err: PresigningConfigError) -> Self {
        OssError::OperationFailed(err.to_string())
    }
}
