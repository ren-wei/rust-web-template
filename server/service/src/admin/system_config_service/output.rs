//! 系统配置管理输出定义

/// 单个配置项
#[derive(Debug, Clone)]
pub struct SystemConfigItemOutput {
    pub key: String,
    /// 当前生效值（库里缺失或值非法时为默认值）
    pub value: String,
    pub description: Option<String>,
    /// 该键的默认值（值为空 / 非法时后端回落的值）
    pub default_value: String,
    /// 整数项的展示单位（如 `小时` / `次`）；文本项与开关项为 `None`
    pub unit: Option<String>,
    /// 是否文本项（后台用文本域编辑；整数项用数字输入框）
    pub is_text: bool,
    /// 是否开关项（后台渲染成开关，值只有 `true` / `false`）
    pub is_bool: bool,
    /// 最近更新时间（毫秒时间戳），库里还没有这一行时为 `None`
    pub updated_at: Option<u64>,
}

/// 系统配置列表
#[derive(Debug, Clone)]
pub struct SystemConfigListOutput {
    pub items: Vec<SystemConfigItemOutput>,
}
