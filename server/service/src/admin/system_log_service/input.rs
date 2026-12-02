//! 系统日志服务输入定义

use serde::{Deserialize, Serialize};

/// 系统日志查询条件
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SystemLogQuery {
    /// systemd 单元名，必须在配置白名单内；缺省用白名单第一个
    pub unit: Option<String>,
    /// 最低级别 0..=7（0=EMERG，3=ERROR，4=WARNING，6=INFO，7=DEBUG），缺省 4
    pub priority: Option<u8>,
    /// 关键词（按正则匹配），最长 128 字符
    pub keyword: Option<String>,
    /// 起始时间：`-15m` / `-2h` / `-1d` 等相对时间，或 `YYYY-MM-DD[ HH:MM[:SS]]` / `today` / `yesterday`
    pub since: Option<String>,
    /// 结束时间，格式同 `since`
    pub until: Option<String>,
    /// 返回行数，缺省取配置
    pub lines: Option<u32>,
    /// 增量游标：传入时忽略时间范围，只返回该游标之后的记录
    pub cursor: Option<String>,
}
