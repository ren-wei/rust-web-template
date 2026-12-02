//! 用户目录查询端口定义

use std::collections::HashMap;

use async_trait::async_trait;

use super::error::UserDirectoryError;

/// 用户目录端口 - 抽象"用户 ID → 可读名称"的批量查询
#[cfg_attr(test, mockall::automock)]
#[async_trait]
pub trait UserDirectoryPort: Send + Sync {
    /// 批量查询用户显示名称，返回 `用户 ID → 显示名称`
    ///
    /// 未登记的 ID（如系统写入的 `-1`）不会出现在结果中，
    /// 调用方按 `None` 处理；空入参不访问数据库。
    async fn find_display_names(
        &self,
        user_ids: &[String],
    ) -> Result<HashMap<String, String>, UserDirectoryError>;
}
