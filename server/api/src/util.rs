//! API 层通用转换工具
//!
//! 接口响应里的时间一律是**毫秒时间戳**（见 `docs/src/development/engineering/code-style.md` 的 API 层规范），
//! 服务层 DTO 里的 `NaiveDateTime` 在这里换算，不让时间类型漏进响应结构体。

/// 库里的本地时间 → 毫秒时间戳
///
/// 审计字段由 `DEFAULT CURRENT_TIMESTAMP` 写入，数据库时区是本地的（compose 设了 `TZ`），
/// 所以按本地时区解释才是墙上时间。
pub fn local_millis(at: chrono::NaiveDateTime) -> u64 {
    at.and_local_timezone(chrono::Local)
        .single()
        .map(|datetime| datetime.timestamp_millis() as u64)
        .unwrap_or_else(|| at.and_utc().timestamp_millis() as u64)
}
