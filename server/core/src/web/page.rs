use serde::{Deserialize, Deserializer, Serialize, de::Error as DeError};

#[derive(Debug, Serialize, Deserialize)]
pub struct PageRequest {
    #[serde(
        default = "default_current",
        deserialize_with = "deserialize_u64_from_string"
    )]
    pub current: u64,
    #[serde(
        default = "default_size",
        deserialize_with = "deserialize_u64_from_string"
    )]
    pub size: u64,
}

fn deserialize_u64_from_string<'de, D>(deserializer: D) -> Result<u64, D::Error>
where
    D: Deserializer<'de>,
{
    let s: String = Deserialize::deserialize(deserializer)?;
    s.parse::<u64>().map_err(DeError::custom)
}

fn default_current() -> u64 {
    1
}

fn default_size() -> u64 {
    10
}

impl Default for PageRequest {
    fn default() -> Self {
        Self {
            current: default_current(),
            size: default_size(),
        }
    }
}

/// 分页数据
#[derive(Debug, Serialize, Default, utoipa::ToSchema)]
pub struct PaginatedData<T> {
    /// 当前页码
    pub current: u64,
    /// 每页大小
    pub size: u64,
    /// 总记录数
    pub total: u64,
    /// 当前页记录
    pub records: Vec<T>,
}
