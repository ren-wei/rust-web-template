//! 系统概览服务输入。

/// 系统概览趋势区间。
#[derive(Debug, Clone, Copy)]
pub struct DashboardStatsRequest {
    pub days: u32,
    /// 为 true 时跳过缓存，直接回源数据库。
    pub refresh: bool,
}
