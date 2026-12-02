//! 对象存储（OSS/S3）基础设施模块
//!
//! 提供对象存储端口（`OssServicePort`）与 AWS S3 实现（`OssServiceAdapter`），
//! 供上传、下载、清理等业务服务复用，避免领域服务反向依赖彼此的基础设施适配器。

mod adapter;
mod cdn_auth;
mod errors;
mod ports;

pub use adapter::OssServiceAdapter;
pub use cdn_auth::{CdnAuth, CdnAuthType};
pub use errors::OssError;
pub use ports::{ObjectMetadata, OssConfig, OssObjectSummary, OssServicePort, PartETag};

// 启用 mock feature 时导出 mock 类型（供依赖方测试使用）
#[cfg(feature = "mock")]
pub use ports::MockOssServicePort;
