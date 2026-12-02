//! 用户运营服务输出定义

use serde::Serialize;
use server_model::entities::sea_orm_active_enums::Status;

/// 用户运营行输出
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CustomerUserOutput {
    pub id: i32,
    pub username: String,
    pub avatar: Option<String>,
    pub email: Option<String>,
    pub phone_number: Option<String>,
    pub status: Status,
    /// 创建时间（时间戳，毫秒）
    pub created_at: u64,
    /// 最近登录（时间戳，毫秒）
    pub last_login_at: Option<u64>,
    /// 最近在线：Redis 心跳键未过期（5 分钟内发过请求）
    pub is_online: bool,
}
