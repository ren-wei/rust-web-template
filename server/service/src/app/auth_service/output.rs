use serde::{Deserialize, Serialize};

/// 令牌类型枚举
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum TokenType {
    /// Bearer 令牌类型
    Bearer,
}

/// APP 认证输出
#[derive(Debug, Serialize, Deserialize)]
pub struct AppAuthOutput {
    /// 访问令牌
    pub token: String,
    /// 刷新令牌
    pub refresh_token: String,
    /// 令牌过期时间（秒）
    pub expires_in: i64,
    /// 令牌类型
    pub token_type: TokenType,
}

/// APP 用户信息输出
#[derive(Debug, Serialize, Deserialize)]
pub struct AppUserInfoOutput {
    /// 用户ID
    pub user_id: i32,
    /// 用户名
    pub username: String,
    /// 头像
    pub avatar: String,
    /// 邮箱
    pub email: String,
    /// 手机号
    pub phone_number: String,
    /// 状态
    pub status: String,
    /// 最后登录时间（时间戳，毫秒）
    pub last_login_at: u64,
}

/// 注册结果输出
#[derive(Debug, Serialize, Deserialize)]
pub struct RegisterOutput {
    /// 用户ID
    pub user_id: i32,
    /// 用户名
    pub username: String,
    /// 注册时间（时间戳，毫秒）
    pub created_at: u64,
    /// 访问令牌（注册即登录，前端可直接当登录态用，不用再收一次登录验证码）
    pub token: String,
    /// 刷新令牌
    pub refresh_token: String,
    /// 令牌过期时间（秒）
    pub expires_in: i64,
    /// 令牌类型
    pub token_type: TokenType,
}

/// Token 刷新输出
#[derive(Debug, Serialize, Deserialize)]
pub struct RefreshTokenOutput {
    /// 新的访问令牌
    pub token: String,
    /// 新的刷新令牌
    pub refresh_token: String,
    /// 令牌过期时间（秒）
    pub expires_in: i64,
    /// 令牌类型
    pub token_type: TokenType,
}
