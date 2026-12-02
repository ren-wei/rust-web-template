//! 对象存储端口定义（依赖注入接口）

use async_trait::async_trait;
use chrono::NaiveDateTime;
use std::collections::HashMap;
use std::sync::Arc;

use super::{cdn_auth::CdnAuth, errors::OssError};

/// 分片 ETag
#[derive(Debug, Clone)]
pub struct PartETag {
    pub part_number: u64,
    pub etag: String,
}

/// 对象列表中的一项
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OssObjectSummary {
    pub key: String,
    pub size: u64,
    pub last_modified: NaiveDateTime,
}

/// 对象存储端口 - 抽象对象存储访问
#[cfg_attr(feature = "mock", mockall::automock)]
#[async_trait]
pub trait OssServicePort: Send + Sync {
    /// 直接写入一个小对象；同名对象会被覆盖
    async fn put_object(
        &self,
        object_key: &str,
        body: Vec<u8>,
        content_type: &str,
    ) -> Result<(), OssError>;

    async fn initiate_multipart_upload(&self, object_key: &str) -> Result<String, OssError>;

    async fn generate_part_presigned_url(
        &self,
        object_key: &str,
        upload_id: &str,
        part_number: u64,
        expires_in: u64,
        headers: Option<HashMap<String, String>>,
    ) -> Result<String, OssError>;

    async fn generate_presigned_url(
        &self,
        object_key: &str,
        expires_in: u64,
        headers: Option<HashMap<String, String>>,
    ) -> Result<String, OssError>;

    async fn list_parts(
        &self,
        object_key: &str,
        upload_id: &str,
    ) -> Result<Vec<PartETag>, OssError>;

    async fn complete_multipart_upload(
        &self,
        object_key: &str,
        upload_id: &str,
        parts: Vec<PartETag>,
    ) -> Result<String, OssError>;

    async fn abort_multipart_upload(
        &self,
        object_key: &str,
        upload_id: &str,
    ) -> Result<(), OssError>;

    async fn delete_object(&self, object_key: &str) -> Result<(), OssError>;
    async fn object_exists(&self, object_key: &str) -> Result<bool, OssError>;
    async fn get_object_metadata(&self, object_key: &str) -> Result<ObjectMetadata, OssError>;
    async fn move_object(&self, from_key: &str, to_key: &str) -> Result<(), OssError>;

    /// 列出 `prefix` 下的对象（S3 ListObjectsV2）
    async fn list_objects(&self, prefix: &str) -> Result<Vec<OssObjectSummary>, OssError>;

    /// 列出 `prefix` 下早于 `cutoff_at` 仍未完成的分片上传（`(object_key, upload_id)`）
    ///
    /// 定时清理任务据此回收客户端中断后残留在对象存储里的分片。
    async fn list_stale_multipart_uploads(
        &self,
        prefix: &str,
        cutoff_at: NaiveDateTime,
    ) -> Result<Vec<(String, String)>, OssError>;
}

/// `Arc<T>` 也实现端口：同一个实例（真实适配器或测试替身）可以分发给多个消费方
#[async_trait]
impl<T: OssServicePort + ?Sized> OssServicePort for Arc<T> {
    async fn put_object(
        &self,
        object_key: &str,
        body: Vec<u8>,
        content_type: &str,
    ) -> Result<(), OssError> {
        (**self).put_object(object_key, body, content_type).await
    }

    async fn initiate_multipart_upload(&self, object_key: &str) -> Result<String, OssError> {
        (**self).initiate_multipart_upload(object_key).await
    }

    async fn generate_part_presigned_url(
        &self,
        object_key: &str,
        upload_id: &str,
        part_number: u64,
        expires_in: u64,
        headers: Option<HashMap<String, String>>,
    ) -> Result<String, OssError> {
        (**self)
            .generate_part_presigned_url(object_key, upload_id, part_number, expires_in, headers)
            .await
    }

    async fn generate_presigned_url(
        &self,
        object_key: &str,
        expires_in: u64,
        headers: Option<HashMap<String, String>>,
    ) -> Result<String, OssError> {
        (**self)
            .generate_presigned_url(object_key, expires_in, headers)
            .await
    }

    async fn list_parts(
        &self,
        object_key: &str,
        upload_id: &str,
    ) -> Result<Vec<PartETag>, OssError> {
        (**self).list_parts(object_key, upload_id).await
    }

    async fn complete_multipart_upload(
        &self,
        object_key: &str,
        upload_id: &str,
        parts: Vec<PartETag>,
    ) -> Result<String, OssError> {
        (**self)
            .complete_multipart_upload(object_key, upload_id, parts)
            .await
    }

    async fn abort_multipart_upload(
        &self,
        object_key: &str,
        upload_id: &str,
    ) -> Result<(), OssError> {
        (**self).abort_multipart_upload(object_key, upload_id).await
    }

    async fn delete_object(&self, object_key: &str) -> Result<(), OssError> {
        (**self).delete_object(object_key).await
    }

    async fn object_exists(&self, object_key: &str) -> Result<bool, OssError> {
        (**self).object_exists(object_key).await
    }

    async fn get_object_metadata(&self, object_key: &str) -> Result<ObjectMetadata, OssError> {
        (**self).get_object_metadata(object_key).await
    }

    async fn move_object(&self, from_key: &str, to_key: &str) -> Result<(), OssError> {
        (**self).move_object(from_key, to_key).await
    }

    async fn list_objects(&self, prefix: &str) -> Result<Vec<OssObjectSummary>, OssError> {
        (**self).list_objects(prefix).await
    }

    async fn list_stale_multipart_uploads(
        &self,
        prefix: &str,
        cutoff_at: NaiveDateTime,
    ) -> Result<Vec<(String, String)>, OssError> {
        (**self)
            .list_stale_multipart_uploads(prefix, cutoff_at)
            .await
    }
}

/// 对象元数据
#[derive(Debug, Clone)]
pub struct ObjectMetadata {
    pub size: u64,
    pub etag: String,
    pub last_modified: String,
    pub content_type: String,
}

/// 对象存储配置
#[derive(Debug, Clone)]
pub struct OssConfig {
    pub endpoint: String,
    pub bucket: String,
    pub access_key_id: String,
    pub access_key_secret: String,
    pub region: String,
    /// 下载加速域名（含协议）；下载默认走 CDN，北京时间 00:00-07:00 时走 OSS 直下
    pub cdn_endpoint: String,
    /// CDN URL 鉴权（`auth_key`）配置；下载 URL 由 CDN 校验、不再产生 OSS 签名
    pub cdn_auth: CdnAuth,
}
