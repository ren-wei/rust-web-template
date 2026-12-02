//! 系统认证服务输入定义

use serde::Deserialize;
use validator::Validate;

/// 账号密码登录输入
#[derive(Deserialize, Validate)]
pub struct LoginInput {
    #[validate(length(
        min = 1,
        max = 50,
        message = "用户名不能为空，且长度不能超过 50 个字符"
    ))]
    pub identifier: String,
    #[validate(length(
        min = 6,
        max = 100,
        message = "密码不能为空，且长度需在 6~100 个字符之间"
    ))]
    pub password: String,
}

/// 刷新令牌输入
#[derive(Deserialize, Validate)]
pub struct RefreshTokenInput {
    #[validate(length(min = 1, message = "刷新令牌不能为空"))]
    pub refresh_token: String,
}
