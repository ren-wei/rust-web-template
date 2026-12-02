//! OSS服务适配器实现
//! 实现`OssServicePort`端口，使用AWS SDK S3操作阿里云OSS
//! 按照OSS_UPLOAD.md要求，支持预签名URL分片上传
//! 阿里云OSS兼容S3 API，因此使用AWS SDK S3

use async_trait::async_trait;
use aws_sdk_s3::{
    Client as S3Client,
    config::Credentials,
    error::SdkError,
    operation::abort_multipart_upload::AbortMultipartUploadError,
    presigning::PresigningConfig,
    primitives::ByteStream,
    types::{CompletedMultipartUpload, CompletedPart},
};
use chrono::{DateTime, FixedOffset, NaiveDateTime, Timelike, Utc};
use server_global::{global::GLOBAL_PRIMARY_S3, project_error, project_warn};
use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;
use tracing::instrument;

use super::{
    errors::OssError,
    ports::{ObjectMetadata, OssConfig, OssObjectSummary, OssServicePort, PartETag},
};

/// 阿里云 OSS 闲时流量按北京时间 00:00-08:00 计价
const OSS_OFF_PEAK_START_HOUR: u32 = 0;
const OSS_OFF_PEAK_END_HOUR: u32 = 8;
/// 提前结束直下，给实际下载时长留余量；08:00 前 1 小时即停止签发 OSS 直下 URL
const OSS_OFF_PEAK_END_MARGIN_MINUTES: u32 = 60;
const BEIJING_OFFSET_SECONDS: i32 = 8 * 60 * 60;

/// OSS服务适配器
/// 使用AWS SDK S3操作阿里云OSS，实现OssServicePort trait
#[derive(Clone)]
pub struct OssServiceAdapter {
    config: Arc<OssConfig>,
    s3_client: Arc<S3Client>,
}

impl OssServiceAdapter {
    /// 创建新的OSS服务适配器
    pub fn new(config: OssConfig) -> Result<Self, OssError> {
        let credentials = Credentials::new(
            &config.access_key_id,
            &config.access_key_secret,
            None,
            None,
            "aliyun-oss",
        );

        let s3_config = aws_sdk_s3::config::Builder::new()
            .credentials_provider(credentials)
            .region(aws_sdk_s3::config::Region::new(config.region.clone()))
            .endpoint_url(config.endpoint.clone())
            .build();

        let s3_client = S3Client::from_conf(s3_config);

        Ok(Self {
            config: Arc::new(config),
            s3_client: Arc::new(s3_client),
        })
    }

    /// 使用全局主客户端创建 OSS 适配器。
    pub async fn with_primary_client(config: OssConfig) -> Result<Self, OssError> {
        let client = GLOBAL_PRIMARY_S3
            .read()
            .await
            .clone()
            .ok_or(OssError::ClientNotInitialized)?;

        Self::with_client(config, client)
    }

    /// 使用指定的共享客户端创建 OSS 适配器。
    pub fn with_client(config: OssConfig, s3_client: Arc<S3Client>) -> Result<Self, OssError> {
        Ok(Self {
            config: Arc::new(config),
            s3_client,
        })
    }

    fn log_sdk_error<E, R>(
        &self,
        operation: &str,
        object_key: Option<&str>,
        upload_id: Option<&str>,
        err: &SdkError<E, R>,
    ) where
        E: std::fmt::Debug,
        R: std::fmt::Debug,
    {
        project_error!(
            "OSS SDK request failed: operation={}, endpoint={}, bucket={}, region={}, object_key={:?}, upload_id={:?}, error={:?}",
            operation,
            self.config.endpoint,
            self.config.bucket,
            self.config.region,
            object_key,
            upload_id,
            err
        );
    }

    /// 按签发时刻选择下载链路：
    /// - 北京时间 00:00-07:00 走 OSS 直下（0.25 元/GB），提前 1 小时给下载时长留余量；
    /// - 其余时段走 CDN 鉴权，避免 OSS 峰值流量 0.5 元/GB。
    async fn generate_download_url_at(
        &self,
        object_key: &str,
        expires_in: u64,
        headers: Option<HashMap<String, String>>,
        now: DateTime<Utc>,
    ) -> Result<String, OssError> {
        let content_disposition = headers.as_ref().and_then(|headers| {
            headers
                .get("Content-Disposition")
                .or_else(|| headers.get("response-content-disposition"))
        });

        if !should_use_oss_direct(now) {
            return Ok(self.config.cdn_auth.sign_download_url(
                &self.config.cdn_endpoint,
                object_key,
                content_disposition.map(String::as_str),
                now,
            ));
        }

        let presigning_config = PresigningConfig::builder()
            .expires_in(Duration::from_secs(expires_in))
            .build()?;

        let request = self
            .s3_client
            .get_object()
            .bucket(&self.config.bucket)
            .key(object_key);

        let request = if let Some(content_disposition) = content_disposition {
            request.response_content_disposition(content_disposition)
        } else {
            request
        };
        let presigned_request = request.presigned(presigning_config).await?;

        Ok(presigned_request.uri().to_string())
    }
}

/// 北京时间当天从 00:00 起经过的分钟数。
fn beijing_minutes(now: DateTime<Utc>) -> u32 {
    let beijing = now.with_timezone(
        &FixedOffset::east_opt(BEIJING_OFFSET_SECONDS).expect("UTC+8 offset is valid"),
    );
    beijing.hour() * 60 + beijing.minute()
}

/// 是否处于 OSS 闲时流量时段。北京时间固定 UTC+8，无夏令时。
fn is_oss_off_peak(now: DateTime<Utc>) -> bool {
    (OSS_OFF_PEAK_START_HOUR * 60..OSS_OFF_PEAK_END_HOUR * 60).contains(&beijing_minutes(now))
}

/// 是否走 OSS 直下。
///
/// 判断依据是下载开始时刻，而不是签名有效期：08:00 前 1 小时停止直下，
/// 让下载有足够时间在闲时内完成；否则跨到 08:00 的部分按 0.5 元/GB 计费。
fn should_use_oss_direct(now: DateTime<Utc>) -> bool {
    let cutoff = OSS_OFF_PEAK_END_HOUR * 60 - OSS_OFF_PEAK_END_MARGIN_MINUTES;
    is_oss_off_peak(now) && beijing_minutes(now) < cutoff
}

/// 阿里云 OSS 的「分片上传不存在」既可能被 SDK 解析成建模错误，也可能只体现在错误码上。
fn is_abort_no_such_upload(err: &AbortMultipartUploadError) -> bool {
    err.is_no_such_upload() || err.meta().code() == Some("NoSuchUpload")
}

#[async_trait]
impl OssServicePort for OssServiceAdapter {
    #[instrument(skip(self, body))]
    async fn put_object(
        &self,
        object_key: &str,
        body: Vec<u8>,
        content_type: &str,
    ) -> Result<(), OssError> {
        self.s3_client
            .put_object()
            .bucket(&self.config.bucket)
            .key(object_key)
            .content_type(content_type)
            .body(ByteStream::from(body))
            .send()
            .await
            .map_err(|err| {
                self.log_sdk_error("put_object", Some(object_key), None, &err);
                OssError::from(err)
            })?;

        Ok(())
    }

    #[instrument(skip(self))]
    async fn initiate_multipart_upload(&self, object_key: &str) -> Result<String, OssError> {
        // 使用AWS S3 SDK初始化分片上传
        let response = self
            .s3_client
            .create_multipart_upload()
            .bucket(&self.config.bucket)
            .key(object_key)
            .send()
            .await
            .map_err(|err| {
                self.log_sdk_error("create_multipart_upload", Some(object_key), None, &err);
                OssError::from(err)
            })?;

        let upload_id = response
            .upload_id()
            .ok_or_else(|| OssError::OperationFailed("No upload ID returned".to_string()))?;

        Ok(upload_id.to_string())
    }

    #[instrument(skip(self))]
    async fn generate_part_presigned_url(
        &self,
        object_key: &str,
        upload_id: &str,
        part_number: u64,
        expires_in: u64,
        headers: Option<HashMap<String, String>>,
    ) -> Result<String, OssError> {
        // 使用AWS S3 SDK生成分片预签名URL
        let presigning_config = PresigningConfig::builder()
            .expires_in(Duration::from_secs(expires_in))
            .build()?;

        let request = self
            .s3_client
            .upload_part()
            .bucket(&self.config.bucket)
            .key(object_key)
            .upload_id(upload_id)
            .part_number(part_number as i32);

        // 添加headers
        // 注意：AWS SDK S3的presigning不支持自定义headers
        // 这些headers需要在客户端上传时添加
        let _ = headers; // 暂时忽略headers参数

        let presigned_request = request.presigned(presigning_config).await?;

        Ok(presigned_request.uri().to_string())
    }

    #[instrument(skip(self))]
    async fn generate_presigned_url(
        &self,
        object_key: &str,
        expires_in: u64,
        headers: Option<HashMap<String, String>>,
    ) -> Result<String, OssError> {
        self.generate_download_url_at(object_key, expires_in, headers, Utc::now())
            .await
    }

    #[instrument(skip(self))]
    async fn list_parts(
        &self,
        object_key: &str,
        upload_id: &str,
    ) -> Result<Vec<PartETag>, OssError> {
        // 使用AWS S3 SDK列举已上传的分片
        let response = self
            .s3_client
            .list_parts()
            .bucket(&self.config.bucket)
            .key(object_key)
            .upload_id(upload_id)
            .send()
            .await
            .map_err(|err| {
                self.log_sdk_error("list_parts", Some(object_key), Some(upload_id), &err);
                if err
                    .as_service_error()
                    .and_then(|service_err| service_err.meta().code())
                    == Some("NoSuchUpload")
                {
                    OssError::NoSuchUpload {
                        upload_id: upload_id.to_string(),
                    }
                } else {
                    OssError::from(err)
                }
            })?;

        let part_etags: Vec<PartETag> = response
            .parts()
            .iter()
            .map(|part| PartETag {
                part_number: part.part_number.unwrap_or(0) as u64,
                etag: part.e_tag().unwrap_or("").to_string(),
            })
            .collect();

        Ok(part_etags)
    }

    #[instrument(skip(self))]
    async fn complete_multipart_upload(
        &self,
        object_key: &str,
        upload_id: &str,
        parts: Vec<PartETag>,
    ) -> Result<String, OssError> {
        // 使用AWS S3 SDK完成分片上传
        let completed_parts: Vec<CompletedPart> = parts
            .into_iter()
            .map(|p| {
                CompletedPart::builder()
                    .part_number(p.part_number as i32)
                    .e_tag(p.etag)
                    .build()
            })
            .collect();

        let completed_upload = CompletedMultipartUpload::builder()
            .set_parts(Some(completed_parts))
            .build();

        let response = self
            .s3_client
            .complete_multipart_upload()
            .bucket(&self.config.bucket)
            .key(object_key)
            .upload_id(upload_id)
            .multipart_upload(completed_upload)
            .send()
            .await
            .map_err(|err| {
                self.log_sdk_error(
                    "complete_multipart_upload",
                    Some(object_key),
                    Some(upload_id),
                    &err,
                );
                OssError::from(err)
            })?;

        let etag = response
            .e_tag()
            .ok_or_else(|| OssError::OperationFailed("No ETag returned".to_string()))?;

        Ok(etag.to_string())
    }

    #[instrument(skip(self))]
    async fn abort_multipart_upload(
        &self,
        object_key: &str,
        upload_id: &str,
    ) -> Result<(), OssError> {
        // 使用AWS S3 SDK取消分片上传
        let result = self
            .s3_client
            .abort_multipart_upload()
            .bucket(&self.config.bucket)
            .key(object_key)
            .upload_id(upload_id)
            .send()
            .await;

        match result {
            Ok(_) => Ok(()),
            // 分片上传已经不存在（此前已 abort / complete，或已被 OSS 生命周期清理）
            // 时目标状态已经达成，按幂等成功处理，避免取消/清理流程被卡住。
            Err(err) if err.as_service_error().is_some_and(is_abort_no_such_upload) => {
                project_warn!(
                    "uploadId no longer exists while aborting multipart upload, treating as cleaned: object_key={}, upload_id={}",
                    object_key,
                    upload_id
                );
                Ok(())
            },
            Err(err) => {
                self.log_sdk_error(
                    "abort_multipart_upload",
                    Some(object_key),
                    Some(upload_id),
                    &err,
                );
                Err(OssError::from(err))
            },
        }
    }

    #[instrument(skip(self))]
    async fn get_object_metadata(&self, object_key: &str) -> Result<ObjectMetadata, OssError> {
        // 使用AWS S3 SDK获取对象元数据
        let response = self
            .s3_client
            .head_object()
            .bucket(&self.config.bucket)
            .key(object_key)
            .send()
            .await
            .map_err(|err| {
                self.log_sdk_error("head_object", Some(object_key), None, &err);
                OssError::from(err)
            })?;

        Ok(ObjectMetadata {
            size: response.content_length.unwrap_or(0) as u64,
            etag: response.e_tag().unwrap_or("").to_string(),
            last_modified: response
                .last_modified
                .map(|dt| dt.to_string())
                .unwrap_or_default(),
            content_type: response.content_type().unwrap_or("").to_string(),
        })
    }

    #[instrument(skip(self))]
    async fn delete_object(&self, object_key: &str) -> Result<(), OssError> {
        self.s3_client
            .delete_object()
            .bucket(&self.config.bucket)
            .key(object_key)
            .send()
            .await
            .map_err(|err| {
                self.log_sdk_error("delete_object", Some(object_key), None, &err);
                OssError::from(err)
            })?;

        Ok(())
    }

    #[instrument(skip(self))]
    async fn object_exists(&self, object_key: &str) -> Result<bool, OssError> {
        let result = self
            .s3_client
            .head_object()
            .bucket(&self.config.bucket)
            .key(object_key)
            .send()
            .await;

        Ok(result.is_ok())
    }

    #[instrument(skip(self))]
    async fn move_object(&self, from_key: &str, to_key: &str) -> Result<(), OssError> {
        if self.object_exists(to_key).await? {
            return Err(OssError::ObjectAlreadyExists);
        }

        let copy_source = format!("{}/{}", self.config.bucket, from_key);
        self.s3_client
            .copy_object()
            .bucket(&self.config.bucket)
            .copy_source(copy_source)
            .key(to_key)
            .send()
            .await
            .map_err(|err| {
                self.log_sdk_error("copy_object", Some(to_key), None, &err);
                OssError::from(err)
            })?;

        self.delete_object(from_key).await?;

        Ok(())
    }

    #[instrument(skip(self))]
    async fn list_objects(&self, prefix: &str) -> Result<Vec<OssObjectSummary>, OssError> {
        let mut objects = Vec::new();
        let mut continuation_token: Option<String> = None;

        loop {
            let mut request = self
                .s3_client
                .list_objects_v2()
                .bucket(&self.config.bucket)
                .prefix(prefix)
                .max_keys(1000);

            if let Some(token) = continuation_token.as_deref() {
                request = request.continuation_token(token);
            }

            let response = request.send().await.map_err(|err| {
                self.log_sdk_error("list_objects_v2", Some(prefix), None, &err);
                OssError::from(err)
            })?;

            objects.extend(response.contents().iter().filter_map(|object| {
                let key = object.key()?;
                let last_modified = object.last_modified()?;
                let last_modified =
                    DateTime::from_timestamp(last_modified.secs(), last_modified.subsec_nanos())?
                        .naive_utc();
                Some(OssObjectSummary {
                    key: key.to_string(),
                    size: object.size().unwrap_or_default().max(0) as u64,
                    last_modified,
                })
            }));

            if response.is_truncated() != Some(true) {
                break;
            }
            continuation_token = response.next_continuation_token().map(ToOwned::to_owned);
            if continuation_token.is_none() {
                break;
            }
        }

        Ok(objects)
    }

    #[instrument(skip(self))]
    async fn list_stale_multipart_uploads(
        &self,
        prefix: &str,
        cutoff_at: NaiveDateTime,
    ) -> Result<Vec<(String, String)>, OssError> {
        let mut uploads = Vec::new();
        let mut key_marker: Option<String> = None;
        let mut upload_id_marker: Option<String> = None;

        loop {
            let mut request = self
                .s3_client
                .list_multipart_uploads()
                .bucket(&self.config.bucket)
                .prefix(prefix)
                .max_uploads(1000);

            if let Some(marker) = key_marker.as_deref() {
                request = request.key_marker(marker);
            }
            if let Some(marker) = upload_id_marker.as_deref() {
                request = request.upload_id_marker(marker);
            }

            let response = request.send().await.map_err(|err| {
                self.log_sdk_error(
                    "list_multipart_uploads",
                    Some(prefix),
                    upload_id_marker.as_deref(),
                    &err,
                );
                OssError::from(err)
            })?;

            uploads.extend(response.uploads().iter().filter_map(|upload| {
                let key = upload.key()?;
                let upload_id = upload.upload_id()?;
                let initiated = upload.initiated()?;
                let initiated_at =
                    DateTime::from_timestamp(initiated.secs(), initiated.subsec_nanos())?
                        .naive_utc();

                if initiated_at < cutoff_at {
                    Some((key.to_string(), upload_id.to_string()))
                } else {
                    None
                }
            }));

            if response.is_truncated() != Some(true) {
                break;
            }

            key_marker = response.next_key_marker().map(ToOwned::to_owned);
            upload_id_marker = response.next_upload_id_marker().map(ToOwned::to_owned);

            if key_marker.is_none() {
                break;
            }
        }

        Ok(uploads)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::oss::CdnAuth;
    use chrono::TimeZone;

    fn test_config() -> OssConfig {
        OssConfig {
            endpoint: "https://oss.example.com".to_string(),
            bucket: "test-bucket".to_string(),
            access_key_id: "test-access-key".to_string(),
            access_key_secret: "test-secret".to_string(),
            region: "us-east-1".to_string(),
            cdn_endpoint: "https://resource.example.com".to_string(),
            cdn_auth: test_cdn_auth(),
        }
    }

    fn test_cdn_auth() -> CdnAuth {
        CdnAuth::new("a", "test-cdn-key".to_string()).expect("测试用鉴权配置应当合法")
    }

    fn at(year: i32, month: u32, day: u32, hour: u32, minute: u32, second: u32) -> DateTime<Utc> {
        Utc.with_ymd_and_hms(year, month, day, hour, minute, second)
            .unwrap()
    }

    #[tokio::test]
    async fn regular_file_uses_cdn_auth_during_peak_hours() {
        let adapter = OssServiceAdapter::new(test_config()).expect("OSS adapter should be created");

        let url = adapter
            .generate_download_url_at("files/hash", 3600, None, at(2025, 1, 1, 4, 0, 0))
            .await
            .expect("download URL should be generated");

        assert!(
            url.starts_with("https://resource.example.com/files/hash?auth_key="),
            "URL: {url}"
        );
        assert!(!url.contains("X-Amz-Signature"), "URL: {url}");
        assert!(!url.contains("oss.example.com"), "URL: {url}");
    }

    #[tokio::test]
    async fn regular_file_uses_oss_presign_during_beijing_off_peak() {
        let adapter = OssServiceAdapter::new(test_config()).expect("OSS adapter should be created");

        // UTC 2024-12-31 16:30 = 北京时间 2025-01-01 00:30
        let url = adapter
            .generate_download_url_at("files/hash", 3600, None, at(2024, 12, 31, 16, 30, 0))
            .await
            .expect("download URL should be generated");

        assert!(
            url.starts_with("https://test-bucket.oss.example.com/files/hash?"),
            "URL: {url}"
        );
        assert!(url.contains("X-Amz-Signature="), "URL: {url}");
        assert!(!url.contains("auth_key="), "URL: {url}");
    }

    #[tokio::test]
    async fn regular_file_uses_cdn_one_hour_before_off_peak_ends() {
        let adapter = OssServiceAdapter::new(test_config()).expect("OSS adapter should be created");

        // UTC 2024-12-31 23:30 = 北京时间 2025-01-01 07:30：仍在闲时，但已进入 1 小时保留期
        let url = adapter
            .generate_download_url_at("files/hash", 60, None, at(2024, 12, 31, 23, 30, 0))
            .await
            .expect("download URL should be generated");

        assert!(
            url.starts_with("https://resource.example.com/files/hash?auth_key="),
            "URL: {url}"
        );
        assert!(!url.contains("X-Amz-Signature"), "URL: {url}");
    }

    #[test]
    fn oss_off_peak_uses_beijing_time_and_ends_at_eight() {
        // 北京时间 23:59:59：不是闲时
        assert!(!is_oss_off_peak(at(2024, 12, 31, 15, 59, 59)));
        // 北京时间 00:00:00：进入闲时
        assert!(is_oss_off_peak(at(2024, 12, 31, 16, 0, 0)));
        // 北京时间 07:59:59：仍是闲时
        assert!(is_oss_off_peak(at(2024, 12, 31, 23, 59, 59)));
        // 北京时间 08:00:00：退出闲时
        assert!(!is_oss_off_peak(at(2025, 1, 1, 0, 0, 0)));
    }

    #[test]
    fn oss_direct_stops_one_hour_before_off_peak_ends() {
        // 北京时间 06:59:59：仍在 07:00 截止线内
        assert!(should_use_oss_direct(at(2024, 12, 31, 22, 59, 59)));
        // 北京时间 07:00:00：进入 1 小时保留期，改走 CDN
        assert!(!should_use_oss_direct(at(2024, 12, 31, 23, 0, 0)));
        // 北京时间 23:59:30：不在闲时
        assert!(!should_use_oss_direct(at(2024, 12, 31, 15, 59, 30)));
        // 北京时间 00:00:30：进入闲时
        assert!(should_use_oss_direct(at(2024, 12, 31, 16, 0, 30)));
    }

    #[tokio::test]
    async fn download_url_contains_response_content_disposition() {
        let adapter = OssServiceAdapter::new(test_config()).expect("OSS adapter should be created");
        let headers = HashMap::from([(
            "Content-Disposition".to_string(),
            "attachment; filename=\"report.txt\"; filename*=UTF-8''report.txt".to_string(),
        )]);

        let url = adapter
            .generate_download_url_at("files/hash", 3600, Some(headers), at(2025, 1, 1, 4, 0, 0))
            .await
            .expect("presigned URL should be generated");

        assert!(url.contains("response-content-disposition="), "URL: {url}");
        assert!(!url.contains("X-Amz-Signature"), "URL: {url}");
    }

    #[tokio::test]
    async fn presigned_part_upload_url_keeps_oss_endpoint() {
        let adapter = OssServiceAdapter::new(test_config()).unwrap();

        let url = adapter
            .generate_part_presigned_url("tmp/uploads/abc", "upload-id", 1, 3600, None)
            .await
            .unwrap();

        assert!(
            url.starts_with("https://test-bucket.oss.example.com/"),
            "URL: {url}"
        );
    }

    #[test]
    fn abort_no_such_upload_is_detected() {
        // SDK 正常解析出建模错误
        let modeled = AbortMultipartUploadError::NoSuchUpload(
            aws_sdk_s3::types::error::NoSuchUpload::builder().build(),
        );
        assert!(is_abort_no_such_upload(&modeled));

        // 未建模的错误仍可通过 OSS 返回的错误码识别
        let coded = AbortMultipartUploadError::generic(
            aws_sdk_s3::error::ErrorMetadata::builder()
                .code("NoSuchUpload")
                .build(),
        );
        assert!(is_abort_no_such_upload(&coded));

        let other = AbortMultipartUploadError::generic(
            aws_sdk_s3::error::ErrorMetadata::builder()
                .code("AccessDenied")
                .build(),
        );
        assert!(!is_abort_no_such_upload(&other));
    }
}
