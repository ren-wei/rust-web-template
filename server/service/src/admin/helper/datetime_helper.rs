//! 查询参数中的时间解析

use chrono::{NaiveDate, NaiveDateTime, NaiveTime};

/// 解析查询参数中的时间，支持 `YYYY-MM-DD HH:MM:SS` 与 `YYYY-MM-DD`
///
/// `end_of_day` 为 true 时，仅给定日期的时间会补到当天 23:59:59
pub fn parse_query_datetime(value: &str, end_of_day: bool) -> Option<NaiveDateTime> {
    let value = value.trim();
    if value.is_empty() {
        return None;
    }

    let formats = ["%Y-%m-%d %H:%M:%S", "%Y-%m-%dT%H:%M:%S"];
    for format in formats {
        if let Ok(datetime) = NaiveDateTime::parse_from_str(value, format) {
            return Some(datetime);
        }
    }

    NaiveDate::parse_from_str(value, "%Y-%m-%d")
        .ok()
        .map(|date| {
            date.and_time(if end_of_day {
                NaiveTime::from_hms_opt(23, 59, 59).unwrap_or_default()
            } else {
                NaiveTime::MIN
            })
        })
}
