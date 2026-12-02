# OSS 上传能力

Bucket 保持私有：上传由客户端直连 OSS，服务端只签发分片 URL、记录任务与元数据。
下载链路（CDN 鉴权与北京时间闲时直下）见 [OSS 下载：CDN 鉴权与闲时直下](../../operations/oss-cdn.md)。

模板保留的是**存储抽象本身**，不带任何具体上传接口：`OssServicePort` 与真实适配器、集成测试的
内存替身都在，业务需要文件上传时按下面的形状新建自己的服务与路由即可。

## 模块位置

| 能力 | 路径 |
|---|---|
| 端口定义 | `server/shared/src/oss/ports.rs` |
| 真实适配器（AWS SDK S3，兼容阿里云 OSS） | `server/shared/src/oss/adapter.rs` |
| CDN URL 鉴权签名 | `server/shared/src/oss/cdn_auth.rs` |
| 启动装配 | `server/initialize/src/aws_s3_initialization.rs` |
| 配置 | `server/config/src/model/s3_config.rs` → `application.yaml` 的 `s3` / `s3_instances` |
| 集成测试替身 | `server/it/src/harness/oss.rs`（`FakeOss`） |

## 端口能力

`OssServicePort` 覆盖业务侧会用到的全部动作，服务只依赖 trait，不直接 new SDK 客户端：

| 分组 | 方法 |
|---|---|
| 简单读写 | `put_object` / `delete_object` / `object_exists` / `get_object_metadata` / `list_objects` |
| 分片上传 | `initiate_multipart_upload` / `generate_part_presigned_url` / `list_parts` / `complete_multipart_upload` / `abort_multipart_upload` |
| 下载签名 | `generate_presigned_url`（OSS 直下）、`generate_download_url`（按时间与对象前缀自动选 CDN 或 OSS） |
| 整理 | `move_object`（不支持原子重命名时用 CopyObject + DeleteObject）、`list_stale_multipart_uploads` |

## 对象键约定

| 用途 | Object Key | 说明 |
|---|---|---|
| 上传中 | `tmp/uploads/{uploadId}` | multipart 临时对象，完成后归档 |
| 内容寻址的最终对象 | `files/{sha256}.{ext}` | 同一份内容只存一份，业务表引用它 |
| 需要长时效展示的小对象 | `template-assets/...` | 编辑器类素材示例：始终走 OSS 预签名，不受 CDN 时段路由影响 |

客户端只使用服务端返回的 URL，不自行拼接对象 Key；对象 Key 的生成规则写在服务里，
便于以后统一调整与清理。

## 推荐的上传时序

业务接口名由业务自己定，这里给的是与端口对齐的最小流程：

```mermaid
sequenceDiagram
    autonumber
    participant Client as 客户端
    participant API as 服务端
    participant DB as PostgreSQL
    participant OSS as OSS

    Client->>API: 初始化上传（大小、分片数、内容哈希）
    API->>DB: 建上传任务（记录声明大小与状态）
    API->>OSS: InitiateMultipartUpload
    API-->>Client: uploadId / 分片大小 / 总片数
    Client->>API: 分批取分片 URL
    API-->>Client: 预签名分片 URL
    Client->>OSS: PUT 分片（不经服务端）
    Client->>API: 完成上传（哈希 + 各分片 ETag）
    API->>OSS: CompleteMultipartUpload
    API->>DB: 按真实大小结算、写业务记录
    API-->>Client: 完成
```

- 所有文件统一走分片模型，小文件视为只有 1 片；
- 预签名 URL 带有效期，过期后重新申请；分片 ETag 从响应头读取，完成时回传；
- 取消与超时的 multipart 必须显式 `abort_multipart_upload`，并交给定时任务兜底
  （用 `list_stale_multipart_uploads` 扫残留，任务在 `server/scheduler/src/registry.rs` 登记）；
- 客户端始终直连 OSS，服务端不转发文件流，因此发布与重启不影响在途上传。

## 秒传与去重（可选）

内容寻址的键设计让秒传成为一段纯数据库逻辑：

1. 客户端先算 SHA-256（web 侧用 `@noble/hashes` 分片增量计算，不把整个文件读进内存），
   服务端查是否已有可用对象；
2. 命中且对象存在 → 中止 multipart、删除临时对象、只加引用；
3. 状态存疑（回收中 / 移动中）→ 一律回退普通上传，宁可多传一次也不要指向不存在的对象；
4. 引用计数归零才真正删对象，删除与秒传之间用状态机与租约避免并发踩踏。

## 配置

```yaml
s3:
    region: "hangzhou"
    endpoint: "https://oss-cn-hangzhou.aliyuncs.com"
    bucket: "CHANGE_ME"
    access_key_id: "CHANGE_ME"
    secret_access_key: "CHANGE_ME"
    cdn_endpoint: "https://resource.example.com"
    cdn_auth:
        auth_type: "a"
        key: "CHANGE_ME"
        url_expire_seconds: 60
```

`s3.cdn_endpoint` 与 `s3.cdn_auth` 是必填项，缺失或无效会让服务启动失败；多桶场景用
`s3_instances` 按名字取客户端，见 `server/initialize/src/aws_s3_initialization.rs`。

## 测试

- 适配器与 CDN 签名逻辑的单测放在 `server/shared/src/oss/`，用固定时间断言「闲时走 OSS、其余走 CDN」的路由结果。
- 集成测试用 `FakeOss`：在装配点替换真实适配器，测试自己扮演客户端直传（`stage_part` / `put_object`），
  再断言服务端调用序列（`it.oss().calls()`）与最终对象；需要错误分支时用 `FakeOss::fail(op, msg)` 注入。
