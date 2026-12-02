//! 内存对象存储：集成测试里的 OSS 替身
//!
//! 被测代码（上传/下载/清理）只认端口 `server_shared::oss::OssServicePort`，
//! 这里给它一个内存实现，于是「客户端直传 OSS」这件事在测试里就是普通函数调用：
//!
//! - **服务端侧**：`initiate_multipart_upload` / `list_parts` / `complete_multipart_upload`
//!   / `get_object_metadata` / `move_object` / `delete_object` 全在内存里完成，语义尽量贴
//!   近 S3（对象不存在报错、`move_object` 撞已有对象返回 `ObjectAlreadyExists`、
//!   删除幂等、中止一个不存在的分片上传会报错）；
//! - **客户端侧**：客户端直传的那些字节由测试自己「塞进去」
//!   （[`FakeOss::stage_part`] 模拟上传一个分片、[`FakeOss::put_object`] 模拟对象已存在），
//!   这样文件大小、分片数等断言完全可控；
//! - **断言侧**：每次调用都记进 [`FakeOss::calls`]，可以断言「哪几步真的发生了、顺序如何」。
//!
//! 为什么不用 mockall：单元测试要的是「按调用序号编排返回值」，而集成测试要的是一份
//! 有状态的替身——上传流程本来就是「先 `init` 拿到 upload_id，再拿它去 `list_parts`」，
//! 状态对不上就没法跑完整条链路。

use std::collections::{BTreeMap, HashMap};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, MutexGuard};

use async_trait::async_trait;
use chrono::{NaiveDateTime, Utc};
use server_shared::oss::{ObjectMetadata, OssError, OssObjectSummary, OssServicePort, PartETag};

/// 假对象存储里的桶名（只出现在返回的预签名 URL 里）
const FAKE_BUCKET: &str = "it-bucket";
/// 预签名 URL 的域名：断言「URL 确实来自 OSS 端口」时认这个前缀
pub const FAKE_OSS_HOST: &str = "https://it-oss.local";

/// 对象存储操作类型：失败注入与调用记录共用
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum OssOp {
    PutObject,
    InitiateMultipartUpload,
    GeneratePartPresignedUrl,
    GeneratePresignedUrl,
    ListParts,
    CompleteMultipartUpload,
    AbortMultipartUpload,
    DeleteObject,
    ObjectExists,
    GetObjectMetadata,
    MoveObject,
    ListObjects,
    ListStaleMultipartUploads,
}

/// 一次 OSS 调用
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OssCall {
    Put {
        object_key: String,
        size: usize,
        content_type: String,
    },
    Initiate {
        object_key: String,
        upload_id: String,
    },
    PartUrl {
        object_key: String,
        upload_id: String,
        part_number: u64,
        expires_in: u64,
    },
    DownloadUrl {
        object_key: String,
        expires_in: u64,
    },
    ListParts {
        object_key: String,
        upload_id: String,
    },
    Complete {
        object_key: String,
        upload_id: String,
        parts: usize,
    },
    Abort {
        object_key: String,
        upload_id: String,
    },
    Delete {
        object_key: String,
    },
    Exists {
        object_key: String,
    },
    Metadata {
        object_key: String,
    },
    Move {
        from: String,
        to: String,
    },
    List {
        prefix: String,
    },
    ListStale {
        prefix: String,
    },
}

impl OssCall {
    /// 这次调用对应哪个操作（做失败注入时对齐用）
    pub fn op(&self) -> OssOp {
        match self {
            OssCall::Put { .. } => OssOp::PutObject,
            OssCall::Initiate { .. } => OssOp::InitiateMultipartUpload,
            OssCall::PartUrl { .. } => OssOp::GeneratePartPresignedUrl,
            OssCall::DownloadUrl { .. } => OssOp::GeneratePresignedUrl,
            OssCall::ListParts { .. } => OssOp::ListParts,
            OssCall::Complete { .. } => OssOp::CompleteMultipartUpload,
            OssCall::Abort { .. } => OssOp::AbortMultipartUpload,
            OssCall::Delete { .. } => OssOp::DeleteObject,
            OssCall::Exists { .. } => OssOp::ObjectExists,
            OssCall::Metadata { .. } => OssOp::GetObjectMetadata,
            OssCall::Move { .. } => OssOp::MoveObject,
            OssCall::List { .. } => OssOp::ListObjects,
            OssCall::ListStale { .. } => OssOp::ListStaleMultipartUploads,
        }
    }

    /// 简短描述（断言失败信息里用）
    pub fn brief(&self) -> String {
        match self {
            OssCall::Put {
                object_key, size, ..
            } => format!("put({object_key}, {size} bytes)"),
            OssCall::Initiate { object_key, .. } => format!("initiate({object_key})"),
            OssCall::PartUrl {
                object_key,
                part_number,
                ..
            } => format!("part_url({object_key}#{part_number})"),
            OssCall::DownloadUrl { object_key, .. } => format!("download_url({object_key})"),
            OssCall::ListParts { object_key, .. } => format!("list_parts({object_key})"),
            OssCall::Complete {
                object_key, parts, ..
            } => format!("complete({object_key}, {parts} parts)"),
            OssCall::Abort { object_key, .. } => format!("abort({object_key})"),
            OssCall::Delete { object_key } => format!("delete({object_key})"),
            OssCall::Exists { object_key } => format!("exists({object_key})"),
            OssCall::Metadata { object_key } => format!("metadata({object_key})"),
            OssCall::Move { from, to } => format!("move({from} -> {to})"),
            OssCall::List { prefix } => format!("list({prefix})"),
            OssCall::ListStale { prefix } => format!("list_stale({prefix})"),
        }
    }

    /// 这次调用操作的对象键（按对象键过滤调用记录用；`move` 取源对象）
    pub fn object_key(&self) -> Option<&str> {
        match self {
            OssCall::Put { object_key, .. }
            | OssCall::Initiate { object_key, .. }
            | OssCall::PartUrl { object_key, .. }
            | OssCall::DownloadUrl { object_key, .. }
            | OssCall::ListParts { object_key, .. }
            | OssCall::Complete { object_key, .. }
            | OssCall::Abort { object_key, .. }
            | OssCall::Delete { object_key }
            | OssCall::Exists { object_key }
            | OssCall::Metadata { object_key } => Some(object_key),
            OssCall::Move { from, .. } => Some(from),
            OssCall::List { .. } | OssCall::ListStale { .. } => None,
        }
    }
}

#[derive(Clone)]
struct FakeUpload {
    object_key: String,
    initiated_at: NaiveDateTime,
    /// part_number → 该分片字节数（客户端直传时由测试声明）
    parts: BTreeMap<u64, u64>,
}

#[derive(Clone)]
struct FakeObject {
    size: u64,
    etag: String,
    content_type: String,
    last_modified: String,
}

#[derive(Default)]
struct Inner {
    uploads: HashMap<String, FakeUpload>,
    objects: HashMap<String, FakeObject>,
    calls: Vec<OssCall>,
    /// 操作级失败注入：命中即返回 `OperationFailed`
    failures: HashMap<OssOp, String>,
}

/// 内存对象存储替身（线程安全，harness 里全进程共享一个实例）
pub struct FakeOss {
    inner: Mutex<Inner>,
    seq: AtomicU64,
}

impl Default for FakeOss {
    fn default() -> Self {
        Self::new()
    }
}

impl FakeOss {
    pub fn new() -> Self {
        Self {
            inner: Mutex::new(Inner::default()),
            seq: AtomicU64::new(0),
        }
    }

    fn lock(&self) -> MutexGuard<'_, Inner> {
        self.inner.lock().unwrap_or_else(|err| err.into_inner())
    }

    // ---------- 测试侧：造数据与断言 ----------

    /// 清空对象、分片与调用记录（失败注入保留，跨用例复位时也一起调用 [`FakeOss::recover`]）
    pub fn reset(&self) {
        let mut inner = self.lock();
        inner.uploads.clear();
        inner.objects.clear();
        inner.calls.clear();
    }

    /// 全部调用记录（按发生顺序）
    pub fn calls(&self) -> Vec<OssCall> {
        self.lock().calls.clone()
    }

    /// 某个操作的调用记录
    pub fn calls_of(&self, op: OssOp) -> Vec<OssCall> {
        self.lock()
            .calls
            .iter()
            .filter(|call| call.op() == op)
            .cloned()
            .collect()
    }

    /// 调用简要序列，例如 `["initiate(...)", "list_parts(...)", "complete(...)"]`
    pub fn call_trace(&self) -> Vec<String> {
        self.lock()
            .calls
            .iter()
            .map(OssCall::brief)
            .collect::<Vec<_>>()
    }

    /// 在途分片上传：`(object_key, upload_id)`
    pub fn uploads(&self) -> Vec<(String, String)> {
        let mut uploads = self
            .lock()
            .uploads
            .iter()
            .map(|(upload_id, upload)| (upload.object_key.clone(), upload_id.clone()))
            .collect::<Vec<_>>();
        uploads.sort();
        uploads
    }

    /// 按对象键找在途分片上传的 `upload_id`（服务端 `init` 时创建的）
    pub fn upload_id_for(&self, object_key: &str) -> Option<String> {
        self.lock()
            .uploads
            .iter()
            .find(|(_, upload)| upload.object_key == object_key)
            .map(|(upload_id, _)| upload_id.clone())
    }

    /// 模拟客户端直传：把一个分片写进 OSS
    ///
    /// 必须先走 `init`（假对象存储里得有这个 `upload_id`），否则 panic——
    /// 分片挂在哪个对象上是由 `initiate_multipart_upload` 决定的。
    pub fn stage_part(&self, upload_id: &str, part_number: u64, size: u64) {
        let mut inner = self.lock();
        if !inner.uploads.contains_key(upload_id) {
            panic!(
                "FakeOss 里没有 upload_id={upload_id} 的分片上传：先调一次上传初始化接口。\
                 在途分片：{:?}",
                inner.uploads.keys().collect::<Vec<_>>()
            );
        }
        let upload = inner
            .uploads
            .get_mut(upload_id)
            .expect("上面刚检查过 upload_id 存在");
        upload.parts.insert(part_number, size);
    }

    /// 模拟客户端直传：对象已在 OSS 里（如断点续传时目标对象已存在）
    pub fn put_object(&self, object_key: &str, size: u64) {
        let mut inner = self.lock();
        inner
            .objects
            .insert(object_key.to_string(), fake_object(size, object_key));
    }

    /// 把分片上传的发起时间往前拨 `hours` 小时（构造「早就该清理」的残留分片）
    pub fn age_upload(&self, upload_id: &str, hours: i64) {
        let mut inner = self.lock();
        let upload = inner
            .uploads
            .get_mut(upload_id)
            .unwrap_or_else(|| panic!("FakeOss 里没有 upload_id={upload_id} 的分片上传"));
        upload.initiated_at -= chrono::Duration::hours(hours);
    }

    /// 把对象的最后修改时间往前拨 `hours` 小时（构造「已过回收保护期」的对象）
    pub fn age_object(&self, object_key: &str, hours: i64) {
        let mut inner = self.lock();
        let object = inner
            .objects
            .get_mut(object_key)
            .unwrap_or_else(|| panic!("FakeOss 里没有对象 {object_key}"));
        let modified_at = object
            .last_modified
            .parse::<NaiveDateTime>()
            .unwrap_or_else(|_| Utc::now().naive_utc());
        object.last_modified = (modified_at - chrono::Duration::hours(hours)).to_string();
    }

    /// 对象是否存在
    pub fn has_object(&self, object_key: &str) -> bool {
        self.lock().objects.contains_key(object_key)
    }

    /// 对象字节数
    pub fn object_size(&self, object_key: &str) -> Option<u64> {
        self.lock()
            .objects
            .get(object_key)
            .map(|object| object.size)
    }

    /// 全部对象键（排序，便于断言）
    pub fn object_keys(&self) -> Vec<String> {
        let mut keys = self.lock().objects.keys().cloned().collect::<Vec<_>>();
        keys.sort();
        keys
    }

    /// 让某个操作失败（用于「对象存储不可用 / 出错」分支）
    pub fn fail(&self, op: OssOp, message: impl Into<String>) {
        self.lock().failures.insert(op, message.into());
    }

    /// 清除全部失败注入
    pub fn recover(&self) {
        self.lock().failures.clear();
    }

    fn part_url(
        &self,
        object_key: &str,
        upload_id: &str,
        part_number: u64,
        expires_in: u64,
    ) -> String {
        format!(
            "{FAKE_OSS_HOST}/{FAKE_BUCKET}/{object_key}?uploadId={upload_id}\
             &partNumber={part_number}&X-Amz-Expires={expires_in}"
        )
    }
}

#[async_trait]
impl OssServicePort for FakeOss {
    async fn put_object(
        &self,
        object_key: &str,
        body: Vec<u8>,
        content_type: &str,
    ) -> Result<(), OssError> {
        let mut inner = self.lock();
        let size = body.len();
        record(
            &mut inner,
            OssCall::Put {
                object_key: object_key.to_string(),
                size,
                content_type: content_type.to_string(),
            },
        )?;
        let mut object = fake_object(size as u64, object_key);
        object.content_type = content_type.to_string();
        object.last_modified = Utc::now().naive_utc().to_string();
        inner.objects.insert(object_key.to_string(), object);
        Ok(())
    }

    async fn initiate_multipart_upload(&self, object_key: &str) -> Result<String, OssError> {
        let mut inner = self.lock();
        let upload_id = format!("it-upload-{}", self.seq.fetch_add(1, Ordering::SeqCst) + 1);
        record(
            &mut inner,
            OssCall::Initiate {
                object_key: object_key.to_string(),
                upload_id: upload_id.clone(),
            },
        )?;

        inner.uploads.insert(
            upload_id.clone(),
            FakeUpload {
                object_key: object_key.to_string(),
                initiated_at: Utc::now().naive_utc(),
                parts: BTreeMap::new(),
            },
        );
        Ok(upload_id)
    }

    async fn generate_part_presigned_url(
        &self,
        object_key: &str,
        upload_id: &str,
        part_number: u64,
        expires_in: u64,
        headers: Option<HashMap<String, String>>,
    ) -> Result<String, OssError> {
        let _ = headers;
        let mut inner = self.lock();
        record(
            &mut inner,
            OssCall::PartUrl {
                object_key: object_key.to_string(),
                upload_id: upload_id.to_string(),
                part_number,
                expires_in,
            },
        )?;

        let upload = inner
            .uploads
            .get(upload_id)
            .ok_or_else(|| no_such_upload(upload_id))?;
        if upload.object_key != object_key {
            return Err(key_mismatch(upload_id, &upload.object_key, object_key));
        }

        Ok(self.part_url(object_key, upload_id, part_number, expires_in))
    }

    async fn generate_presigned_url(
        &self,
        object_key: &str,
        expires_in: u64,
        headers: Option<HashMap<String, String>>,
    ) -> Result<String, OssError> {
        let _ = headers;
        let mut inner = self.lock();
        record(
            &mut inner,
            OssCall::DownloadUrl {
                object_key: object_key.to_string(),
                expires_in,
            },
        )?;

        Ok(format!(
            "{FAKE_OSS_HOST}/{FAKE_BUCKET}/{object_key}?X-Amz-Expires={expires_in}"
        ))
    }

    async fn list_parts(
        &self,
        object_key: &str,
        upload_id: &str,
    ) -> Result<Vec<PartETag>, OssError> {
        let mut inner = self.lock();
        record(
            &mut inner,
            OssCall::ListParts {
                object_key: object_key.to_string(),
                upload_id: upload_id.to_string(),
            },
        )?;

        let upload = inner
            .uploads
            .get(upload_id)
            .ok_or_else(|| no_such_upload(upload_id))?;
        if upload.object_key != object_key {
            return Err(key_mismatch(upload_id, &upload.object_key, object_key));
        }

        Ok(upload
            .parts
            .keys()
            .map(|part_number| PartETag {
                part_number: *part_number,
                etag: part_etag(*part_number),
            })
            .collect())
    }

    async fn complete_multipart_upload(
        &self,
        object_key: &str,
        upload_id: &str,
        parts: Vec<PartETag>,
    ) -> Result<String, OssError> {
        let mut inner = self.lock();
        record(
            &mut inner,
            OssCall::Complete {
                object_key: object_key.to_string(),
                upload_id: upload_id.to_string(),
                parts: parts.len(),
            },
        )?;

        let upload = inner
            .uploads
            .get(upload_id)
            .cloned()
            .ok_or_else(|| no_such_upload(upload_id))?;
        if upload.object_key != object_key {
            return Err(key_mismatch(upload_id, &upload.object_key, object_key));
        }

        // 合并后的对象大小 = 各分片字节数之和；没被 `stage_part` 声明的分片按 0 计
        let size = parts
            .iter()
            .map(|part| upload.parts.get(&part.part_number).copied().unwrap_or(0))
            .sum::<u64>();
        let etag = format!("\"it-multipart-{upload_id}\"");
        inner.uploads.remove(upload_id);
        inner.objects.insert(
            object_key.to_string(),
            FakeObject {
                size,
                etag: etag.clone(),
                content_type: "application/octet-stream".to_string(),
                last_modified: Utc::now().naive_utc().to_string(),
            },
        );

        Ok(etag)
    }

    async fn abort_multipart_upload(
        &self,
        object_key: &str,
        upload_id: &str,
    ) -> Result<(), OssError> {
        let mut inner = self.lock();
        record(
            &mut inner,
            OssCall::Abort {
                object_key: object_key.to_string(),
                upload_id: upload_id.to_string(),
            },
        )?;

        // 与 S3 一致：中止一个不存在的分片上传会报错
        let upload = inner
            .uploads
            .remove(upload_id)
            .ok_or_else(|| no_such_upload(upload_id))?;
        if upload.object_key != object_key {
            return Err(key_mismatch(upload_id, &upload.object_key, object_key));
        }

        Ok(())
    }

    async fn delete_object(&self, object_key: &str) -> Result<(), OssError> {
        let mut inner = self.lock();
        record(
            &mut inner,
            OssCall::Delete {
                object_key: object_key.to_string(),
            },
        )?;

        // 与 S3 一致：删除不存在的对象也返回成功
        inner.objects.remove(object_key);
        Ok(())
    }

    async fn object_exists(&self, object_key: &str) -> Result<bool, OssError> {
        let mut inner = self.lock();
        record(
            &mut inner,
            OssCall::Exists {
                object_key: object_key.to_string(),
            },
        )?;

        Ok(inner.objects.contains_key(object_key))
    }

    async fn get_object_metadata(&self, object_key: &str) -> Result<ObjectMetadata, OssError> {
        let mut inner = self.lock();
        record(
            &mut inner,
            OssCall::Metadata {
                object_key: object_key.to_string(),
            },
        )?;

        let object = inner
            .objects
            .get(object_key)
            .ok_or_else(|| no_such_key(object_key))?;

        Ok(ObjectMetadata {
            size: object.size,
            etag: object.etag.clone(),
            last_modified: object.last_modified.clone(),
            content_type: object.content_type.clone(),
        })
    }

    async fn move_object(&self, from_key: &str, to_key: &str) -> Result<(), OssError> {
        let mut inner = self.lock();
        record(
            &mut inner,
            OssCall::Move {
                from: from_key.to_string(),
                to: to_key.to_string(),
            },
        )?;

        // 与 S3 的「先查后拷」实现一致：目标已存在时给业务层一个可识别的错误
        if inner.objects.contains_key(to_key) {
            return Err(OssError::ObjectAlreadyExists);
        }
        let object = inner
            .objects
            .remove(from_key)
            .ok_or_else(|| no_such_key(from_key))?;
        inner.objects.insert(to_key.to_string(), object);

        Ok(())
    }

    async fn list_objects(&self, prefix: &str) -> Result<Vec<OssObjectSummary>, OssError> {
        let mut inner = self.lock();
        record(
            &mut inner,
            OssCall::List {
                prefix: prefix.to_string(),
            },
        )?;

        let mut objects = inner
            .objects
            .iter()
            .filter(|(key, _)| key.starts_with(prefix))
            .map(|(key, object)| OssObjectSummary {
                key: key.clone(),
                size: object.size,
                last_modified: object
                    .last_modified
                    .parse()
                    .unwrap_or_else(|_| Utc::now().naive_utc()),
            })
            .collect::<Vec<_>>();
        objects.sort_by(|left, right| left.key.cmp(&right.key));
        Ok(objects)
    }

    async fn list_stale_multipart_uploads(
        &self,
        prefix: &str,
        cutoff_at: NaiveDateTime,
    ) -> Result<Vec<(String, String)>, OssError> {
        let mut inner = self.lock();
        record(
            &mut inner,
            OssCall::ListStale {
                prefix: prefix.to_string(),
            },
        )?;

        let mut stale = inner
            .uploads
            .iter()
            .filter(|(_, upload)| {
                upload.object_key.starts_with(prefix) && upload.initiated_at < cutoff_at
            })
            .map(|(upload_id, upload)| (upload.object_key.clone(), upload_id.clone()))
            .collect::<Vec<_>>();
        stale.sort();

        Ok(stale)
    }
}

fn record(inner: &mut Inner, call: OssCall) -> Result<(), OssError> {
    let op = call.op();
    inner.calls.push(call);

    match inner.failures.get(&op) {
        Some(message) => Err(OssError::OperationFailed(message.clone())),
        None => Ok(()),
    }
}

fn fake_object(size: u64, object_key: &str) -> FakeObject {
    FakeObject {
        size,
        etag: format!("\"it-object-{}\"", object_key.len()),
        content_type: "application/octet-stream".to_string(),
        last_modified: Utc::now().naive_utc().to_string(),
    }
}

fn part_etag(part_number: u64) -> String {
    format!("\"it-part-{part_number}\"")
}

fn no_such_upload(upload_id: &str) -> OssError {
    OssError::NoSuchUpload {
        upload_id: upload_id.to_string(),
    }
}

fn no_such_key(object_key: &str) -> OssError {
    OssError::OperationFailed(format!("NoSuchKey: {object_key}"))
}

fn key_mismatch(upload_id: &str, expected: &str, actual: &str) -> OssError {
    OssError::OperationFailed(format!("upload {upload_id} 属于 {expected}，不是 {actual}"))
}
