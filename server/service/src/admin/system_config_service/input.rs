//! 系统配置管理输入定义

/// 单个配置项的写入请求
#[derive(Debug, Clone)]
pub struct SystemConfigItemInput {
    pub key: String,
    pub value: String,
}

/// 保存系统配置（按键更新，未提及的键保持原值）
#[derive(Debug, Clone)]
pub struct UpdateSystemConfigInput {
    pub items: Vec<SystemConfigItemInput>,
}
