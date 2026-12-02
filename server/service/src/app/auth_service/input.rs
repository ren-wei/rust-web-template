use serde::Deserialize;

/// 验证码类型
#[derive(Debug, Clone, Deserialize, PartialEq)]
pub enum VerificationType {
    Email,
    Sms,
}

impl std::fmt::Display for VerificationType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            VerificationType::Email => write!(f, "email"),
            VerificationType::Sms => write!(f, "sms"),
        }
    }
}

/// 验证码用途
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum VerificationPurpose {
    Register,
    ResetPassword,
    BindEmail,
    BindPhone,
    Login,
}

impl std::fmt::Display for VerificationPurpose {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            VerificationPurpose::Register => write!(f, "register"),
            VerificationPurpose::ResetPassword => write!(f, "reset_password"),
            VerificationPurpose::BindEmail => write!(f, "bind_email"),
            VerificationPurpose::BindPhone => write!(f, "bind_phone"),
            VerificationPurpose::Login => write!(f, "login"),
        }
    }
}

/// APP 用户注册输入
#[derive(Deserialize)]
pub struct AppRegisterInput {
    pub username: Option<String>,
    pub password: String,
    pub email: Option<String>,
    pub phone_number: Option<String>,
    /// 验证码（邮箱或手机号注册时需要）
    pub verification_code: String,
}

/// APP 用户登录输入
#[derive(Deserialize)]
pub struct AppLoginInput {
    pub identifier: String,
    pub password: String,
    /// 验证码（必填）
    pub verification_code: String,
}

/// 刷新 Token 输入
#[derive(Deserialize)]
pub struct RefreshTokenInput {
    pub refresh_token: String,
}

/// 重置密码输入
#[derive(Deserialize)]
pub struct ResetPasswordInput {
    pub identifier: String,
    pub new_password: String,
    pub verification_code: String,
    /// 验证类型
    pub verification_type: VerificationType,
}

/// 修改密码输入（已登录用户）
#[derive(Deserialize)]
pub struct ChangePasswordInput {
    pub old_password: String,
    pub new_password: String,
}

/// 更新个人资料输入
#[derive(Deserialize)]
pub struct UpdateProfileInput {
    pub username: String,
}

/// 发送验证码输入
#[derive(Deserialize)]
pub struct SendVerificationCodeInput {
    /// 目标（邮箱或手机号）
    pub target: String,
    /// 验证类型
    pub verification_type: VerificationType,
    /// 验证用途
    pub purpose: VerificationPurpose,
}
