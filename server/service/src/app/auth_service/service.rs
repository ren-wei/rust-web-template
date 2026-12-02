//! 重构后的 Auth Service
//! 使用依赖注入模式，通过端口抽象外部依赖

use super::input::{
    AppLoginInput, AppRegisterInput, ChangePasswordInput, RefreshTokenInput, ResetPasswordInput,
    UpdateProfileInput, VerificationPurpose, VerificationType,
};
use super::output::{
    AppAuthOutput, AppUserInfoOutput, RefreshTokenOutput, RegisterOutput, TokenType,
};
use async_trait::async_trait;
use chrono::Utc;
use sea_orm::{ActiveValue, Set};
use server_constant::definition::Audience;
use server_model::entities::sea_orm_active_enums::Status;
use server_model::entities::sea_orm_active_enums::UserSource;
use server_model::entities::tb_user::ActiveModel as TbUserActiveModel;
use server_model::entities::tb_user::Model as TbUserModel;
use tracing::instrument;
use ulid::Ulid;

use crate::{
    app::{auth_service::AppAuthError, verification_service::TAppVerificationService},
    project_error, project_info,
};

use super::ports::{
    ConfigPort, JwtServicePort, PasswordServicePort, TokenStoragePort, UserRepositoryPort,
};

use std::sync::Arc;

/// 用户名显示名最大长度（与 tb_user.username 列一致）
const MAX_USERNAME_LEN: usize = 50;

/// Auth Service Trait
#[async_trait]
pub trait TAppAuthService: Send + Sync {
    /// 用户注册
    async fn register(&self, input: AppRegisterInput) -> Result<RegisterOutput, AppAuthError>;

    /// 用户登录
    async fn login(&self, input: AppLoginInput) -> Result<AppAuthOutput, AppAuthError>;

    /// 刷新 Token
    async fn refresh_token(
        &self,
        input: RefreshTokenInput,
    ) -> Result<RefreshTokenOutput, AppAuthError>;

    /// 退出登录
    async fn logout(&self, user_id: i32, token: &str) -> Result<(), AppAuthError>;

    /// 重置密码
    async fn reset_password(&self, input: ResetPasswordInput) -> Result<(), AppAuthError>;

    /// 修改密码（已登录用户）
    async fn change_password(
        &self,
        user_id: i32,
        input: ChangePasswordInput,
    ) -> Result<(), AppAuthError>;

    /// 更新个人资料（当前仅用户名显示名）
    async fn update_profile(
        &self,
        user_id: i32,
        input: UpdateProfileInput,
    ) -> Result<AppUserInfoOutput, AppAuthError>;

    /// 获取用户信息
    async fn get_user_info(&self, user_id: i32) -> Result<AppUserInfoOutput, AppAuthError>;

    /// 发送验证码（注册 / 重置密码等场景）
    async fn send_verification_code(
        &self,
        target: &str,
        verification_type: VerificationType,
        purpose: VerificationPurpose,
    ) -> Result<(), AppAuthError>;
}

/// 依赖注入的 Auth Service
#[derive(Clone)]
pub struct AppAuthService {
    token_storage: Arc<dyn TokenStoragePort>,
    config: Arc<dyn ConfigPort>,
    password_service: Arc<dyn PasswordServicePort>,
    jwt_service: Arc<dyn JwtServicePort>,
    user_repository: Arc<dyn UserRepositoryPort>,
    verification_service: Arc<dyn TAppVerificationService>,
}

impl AppAuthService {
    /// 创建新的 Auth Service 实例
    pub fn new(
        token_storage: Box<dyn TokenStoragePort>,
        config: Box<dyn ConfigPort>,
        password_service: Box<dyn PasswordServicePort>,
        jwt_service: Box<dyn JwtServicePort>,
        user_repository: Box<dyn UserRepositoryPort>,
        verification_service: Arc<dyn TAppVerificationService>,
    ) -> Self {
        Self {
            token_storage: Arc::from(token_storage),
            config: Arc::from(config),
            password_service: Arc::from(password_service),
            jwt_service: Arc::from(jwt_service),
            user_repository: Arc::from(user_repository),
            verification_service,
        }
    }

    /// 生成认证输出（包含刷新令牌存储）
    async fn generate_auth_output(
        &self,
        user_id: i32,
        username: String,
    ) -> Result<AppAuthOutput, AppAuthError> {
        let jwt_config = self.config.get_jwt_config().await?;

        // 生成访问令牌
        let token = self
            .jwt_service
            .generate_token(
                &user_id.to_string(),
                Audience::MobileApp.as_str(),
                &username,
                vec!["app_user".to_string()],
                "app",
            )
            .await?;

        // 生成刷新令牌
        let refresh_token = Ulid::new().to_string();
        let refresh_expire = jwt_config.refresh_expire as u64;

        // 存储刷新令牌
        self.token_storage
            .store_refresh_token(&refresh_token, user_id, &username, refresh_expire)
            .await?;

        // 将刷新令牌添加到用户的刷新令牌集合中
        self.token_storage
            .add_user_refresh_token(user_id, &refresh_token, refresh_expire)
            .await?;

        Ok(AppAuthOutput {
            token,
            refresh_token,
            expires_in: jwt_config.expire,
            token_type: TokenType::Bearer,
        })
    }

    /// 检查用户状态
    fn check_user_status(&self, status: &Status) -> Result<(), AppAuthError> {
        match status {
            Status::Enabled => Ok(()),
            Status::Disabled | Status::Banned => {
                project_error!("User disabled: status={:?}", status);
                Err(AppAuthError::UserDisabled)
            },
        }
    }

    /// 规范化用户名显示名
    fn normalize_username(raw: &str) -> Result<String, AppAuthError> {
        let username = raw.trim();
        if username.is_empty() || username.chars().count() > MAX_USERNAME_LEN {
            return Err(AppAuthError::InvalidUsername);
        }
        Ok(username.to_string())
    }

    /// 按注册方式生成默认显示名
    fn default_username(input: &AppRegisterInput) -> Result<String, AppAuthError> {
        if let Some(email) = input.email.as_deref()
            && let Some(local) = email
                .split('@')
                .next()
                .map(str::trim)
                .filter(|v| !v.is_empty())
        {
            return Ok(local.chars().take(MAX_USERNAME_LEN).collect());
        }

        if let Some(phone) = input.phone_number.as_deref() {
            let digits: String = phone.chars().filter(|c| c.is_ascii_digit()).collect();
            if digits.len() >= 4 {
                return Ok(format!("用户{}", &digits[digits.len() - 4..]));
            }
        }

        Err(AppAuthError::EmailOrPhoneNotProvided)
    }

    /// 判断登录标识类型；用户名等其它值一律拒绝
    fn classify_identifier(identifier: &str) -> Result<VerificationType, AppAuthError> {
        let identifier = identifier.trim();
        if identifier.contains('@') {
            return Ok(VerificationType::Email);
        }

        let digits = identifier.strip_prefix('+').unwrap_or(identifier);
        if !digits.is_empty() && digits.chars().all(|c| c.is_ascii_digit()) {
            return Ok(VerificationType::Sms);
        }

        Err(AppAuthError::InvalidLoginIdentifier)
    }

    /// 规范化邮箱后缀：去掉可选的 `@` / 前导点并转小写。
    fn normalize_email_suffix(raw: &str) -> Option<String> {
        let suffix = raw
            .trim()
            .trim_start_matches(['@', '.'])
            .trim_end_matches('.')
            .to_ascii_lowercase();
        (!suffix.is_empty()).then_some(suffix)
    }

    /// 判断邮箱域名是否命中白名单；空白名单表示不限制。
    fn is_email_suffix_allowed(email: &str, whitelist: &[String]) -> bool {
        if whitelist.is_empty() {
            return true;
        }

        let Some((_, domain)) = email.trim().rsplit_once('@') else {
            return false;
        };
        let domain = domain.trim_end_matches('.').to_ascii_lowercase();
        if domain.is_empty() {
            return false;
        }

        whitelist
            .iter()
            .filter_map(|suffix| Self::normalize_email_suffix(suffix))
            .any(|suffix| domain == suffix || domain.ends_with(&format!(".{suffix}")))
    }

    fn user_info_output(user: TbUserModel) -> AppUserInfoOutput {
        AppUserInfoOutput {
            user_id: user.id,
            username: user.username,
            avatar: user.avatar.unwrap_or_default(),
            email: user.email.unwrap_or_default(),
            phone_number: user.phone_number.unwrap_or_default(),
            status: format!("{:?}", user.status),
            last_login_at: user
                .last_login_at
                .map(|t| t.and_utc().timestamp_millis() as u64)
                .unwrap_or(0),
        }
    }

    /// 校验登录验证码
    ///
    /// 验证类型按登录标识符推断；用户名登录时退化为该用户已绑定的邮箱/手机号。
    async fn verify_login_code(
        &self,
        user: &TbUserModel,
        input: &AppLoginInput,
        verification_type: VerificationType,
    ) -> Result<(), AppAuthError> {
        // 确定验证目标
        let target = match verification_type {
            VerificationType::Email => {
                if let Some(email) = user.email.as_ref().filter(|email| !email.is_empty()) {
                    email.clone()
                } else {
                    project_error!("User has no email bound: user_id={}", user.id);
                    return Err(AppAuthError::EmailUnbound);
                }
            },
            VerificationType::Sms => {
                if let Some(phone) = user.phone_number.as_ref().filter(|phone| !phone.is_empty()) {
                    phone.clone()
                } else {
                    project_error!("User has no phone bound: user_id={}", user.id);
                    return Err(AppAuthError::PhoneUnbound);
                }
            },
        };

        self.verification_service
            .verify_code(&target, &verification_type, &input.verification_code)
            .await?;

        Ok(())
    }
}

#[async_trait]
impl TAppAuthService for AppAuthService {
    #[instrument(skip(self, input))]
    async fn register(&self, input: AppRegisterInput) -> Result<RegisterOutput, AppAuthError> {
        let username = match input.username.as_deref() {
            Some(value) => Self::normalize_username(value)?,
            None => Self::default_username(&input)?,
        };

        // 邮箱注册先校验后缀白名单，再查唯一性
        if let Some(ref email) = input.email {
            let registration_config = self.config.get_registration_config().await?;
            if !Self::is_email_suffix_allowed(email, &registration_config.email_suffix_whitelist) {
                project_error!(
                    "Email suffix not in registration allowlist: email={}",
                    email
                );
                return Err(AppAuthError::EmailSuffixNotAllowed);
            }

            if self.user_repository.exists_by_email(email).await? {
                project_error!("Email already exists: email={}", email);
                return Err(AppAuthError::UserAlreadyExists);
            }
        }

        // 检查手机号是否已存在
        if let Some(ref phone) = input.phone_number
            && self.user_repository.exists_by_phone(phone).await?
        {
            project_error!("Phone already exists: phone={}", phone);
            return Err(AppAuthError::UserAlreadyExists);
        }

        // 验证验证码
        let verification_code = input.verification_code;
        // 确定验证目标（邮箱或手机号）
        let target = if let Some(ref email) = input.email {
            email
        } else if let Some(ref phone) = input.phone_number {
            phone
        } else {
            project_error!(
                "Neither email nor phone provided at registration: username={}",
                username
            );
            return Err(AppAuthError::EmailOrPhoneNotProvided);
        };

        // 确定验证类型
        let verification_type = if input.email.is_some() {
            VerificationType::Email
        } else {
            VerificationType::Sms
        };

        // 验证验证码
        self.verification_service
            .verify_code(target, &verification_type, &verification_code)
            .await?;

        // 加密密码
        let hashed_password = self
            .password_service
            .hash_password(input.password.as_bytes())
            .map_err(|_| AppAuthError::PasswordHashError)?;

        // 创建用户
        let now = Utc::now().naive_utc();
        let active_model = TbUserActiveModel {
            id: ActiveValue::NotSet,
            open_id: Set(Some(Ulid::new().to_string())),
            username: Set(username.clone()),
            password: Set(hashed_password),
            avatar: Set(Some(String::new())),
            email: Set(input.email),
            phone_number: Set(input.phone_number),
            status: Set(Status::Enabled),
            created_at: Set(now),
            updated_at: Set(now),
            // 注册即登录，直接记一次登录时间
            last_login_at: Set(Some(now)),

            source: Set(UserSource::SelfRegistered),
            ..Default::default()
        };

        let user = self.user_repository.create_user(active_model).await?;

        project_info!(
            "User registered: user_id={}, username={}",
            user.id,
            user.username
        );

        // 注册即登录：验证码在本请求里已经校验并消费，直接签发令牌，
        // 前端不用再让用户收一次登录验证码
        let auth = self
            .generate_auth_output(user.id, user.username.clone())
            .await?;

        Ok(RegisterOutput {
            user_id: user.id,
            username: user.username,
            created_at: user.created_at.and_utc().timestamp_millis() as u64,
            token: auth.token,
            refresh_token: auth.refresh_token,
            expires_in: auth.expires_in,
            token_type: auth.token_type,
        })
    }

    #[instrument(skip(self, input), fields(identifier = %input.identifier))]
    async fn login(&self, input: AppLoginInput) -> Result<AppAuthOutput, AppAuthError> {
        let identifier = input.identifier.trim().to_string();
        let verification_type = Self::classify_identifier(&identifier)?;

        // 登录不自动建号；新用户必须先走注册流程
        let user = self
            .user_repository
            .find_by_identifier(&identifier)
            .await?
            .ok_or(AppAuthError::UserNotFound)?;

        // 检查用户状态
        self.check_user_status(&user.status)?;

        // 验证密码
        if !self
            .password_service
            .verify_password(input.password.as_bytes(), &user.password)
            .map_err(|_| AppAuthError::WrongPassword)?
        {
            project_error!("Incorrect password: user_id={}", user.id);
            return Err(AppAuthError::WrongPassword);
        }

        self.verify_login_code(&user, &input, verification_type)
            .await?;

        // 更新最后登录时间
        let active_model = TbUserActiveModel {
            id: ActiveValue::Unchanged(user.id),
            last_login_at: Set(Some(Utc::now().naive_utc())),
            ..Default::default()
        };
        self.user_repository.update_user(active_model).await?;

        // 生成 Token
        let auth_output = self
            .generate_auth_output(user.id, user.username.clone())
            .await?;

        project_info!(
            "User logged in: user_id={}, username={}",
            user.id,
            user.username
        );

        Ok(auth_output)
    }

    #[instrument(skip(self, input))]
    async fn refresh_token(
        &self,
        input: RefreshTokenInput,
    ) -> Result<RefreshTokenOutput, AppAuthError> {
        // 1. 验证刷新令牌是否有效
        let token_info = self
            .token_storage
            .get_refresh_token_info(&input.refresh_token)
            .await?
            .ok_or(AppAuthError::InvalidRefreshToken)?;

        let (user_id, _username, _) = token_info;

        // 2. 查找用户
        let user = self
            .user_repository
            .find_by_id(user_id)
            .await?
            .ok_or(AppAuthError::UserNotFound)?;

        // 3. 检查用户状态
        self.check_user_status(&user.status)?;

        // 4. 删除旧的刷新令牌（实现刷新令牌轮换）
        self.token_storage
            .delete_refresh_token(&input.refresh_token)
            .await?;

        // 5. 生成新的访问令牌和刷新令牌
        let auth_output = self
            .generate_auth_output(user.id, user.username.clone())
            .await?;

        project_info!(
            "Token refreshed: user_id={}, username={}",
            user.id,
            user.username
        );

        Ok(RefreshTokenOutput {
            token: auth_output.token,
            refresh_token: auth_output.refresh_token,
            expires_in: auth_output.expires_in,
            token_type: auth_output.token_type,
        })
    }

    #[instrument(skip(self, token))]
    async fn logout(&self, user_id: i32, token: &str) -> Result<(), AppAuthError> {
        let jwt_config = self.config.get_jwt_config().await?;

        // 1. 将当前访问令牌加入黑名单
        self.token_storage
            .blacklist_token(token, jwt_config.expire as u64)
            .await?;

        // 2. 删除该用户的所有刷新令牌
        let tokens = self.token_storage.get_user_refresh_tokens(user_id).await?;

        for refresh_token in tokens {
            self.token_storage
                .delete_refresh_token(&refresh_token)
                .await?;
        }

        // 删除用户的刷新令牌集合
        self.token_storage
            .delete_user_refresh_tokens(user_id)
            .await?;

        project_info!("User logged out: user_id={}", user_id);
        Ok(())
    }

    #[instrument(skip(self, input))]
    async fn reset_password(&self, input: ResetPasswordInput) -> Result<(), AppAuthError> {
        let identifier = input.identifier.trim().to_string();
        let verification_type = Self::classify_identifier(&identifier)?;
        if input.verification_type != verification_type {
            project_error!(
                "Reset password verification type does not match login identifier: identifier={}, type={}",
                identifier,
                input.verification_type
            );
            return Err(AppAuthError::InvalidLoginIdentifier);
        }

        // 查找用户
        let user = self
            .user_repository
            .find_by_identifier(&identifier)
            .await?
            .ok_or(AppAuthError::UserNotFound)?;

        let target = match verification_type {
            VerificationType::Email => user
                .email
                .as_ref()
                .filter(|email| !email.is_empty())
                .cloned()
                .ok_or(AppAuthError::EmailUnbound)?,
            VerificationType::Sms => user
                .phone_number
                .as_ref()
                .filter(|phone| !phone.is_empty())
                .cloned()
                .ok_or(AppAuthError::PhoneUnbound)?,
        };

        // 验证验证码
        self.verification_service
            .verify_code(&target, &verification_type, &input.verification_code)
            .await?;

        // 加密新密码
        let hashed_password = self
            .password_service
            .hash_password(input.new_password.as_bytes())
            .map_err(|_| AppAuthError::PasswordHashError)?;

        // 更新密码
        let active_model = TbUserActiveModel {
            id: ActiveValue::Unchanged(user.id),
            password: Set(hashed_password),
            updated_at: Set(Utc::now().naive_utc()),
            ..Default::default()
        };

        self.user_repository.update_user(active_model).await?;

        project_info!("User reset password successfully: user_id={}", user.id);

        Ok(())
    }

    #[instrument(skip(self, input))]
    async fn change_password(
        &self,
        user_id: i32,
        input: ChangePasswordInput,
    ) -> Result<(), AppAuthError> {
        // 查找用户
        let user = self
            .user_repository
            .find_by_id(user_id)
            .await?
            .ok_or(AppAuthError::UserNotFound)?;

        // 验证旧密码
        if !self
            .password_service
            .verify_password(input.old_password.as_bytes(), &user.password)
            .map_err(|_| AppAuthError::WrongPassword)?
        {
            project_error!("Old password incorrect: user_id={}", user_id);
            return Err(AppAuthError::WrongPassword);
        }

        // 检查新旧密码是否相同
        if input.old_password == input.new_password {
            project_error!("New password same as old password: user_id={}", user_id);
            return Err(AppAuthError::SamePassword);
        }

        // 加密新密码
        let hashed_password = self
            .password_service
            .hash_password(input.new_password.as_bytes())
            .map_err(|_| AppAuthError::PasswordHashError)?;

        // 更新密码
        let active_model = TbUserActiveModel {
            id: ActiveValue::Unchanged(user_id),
            password: Set(hashed_password),
            updated_at: Set(Utc::now().naive_utc()),
            ..Default::default()
        };

        self.user_repository.update_user(active_model).await?;

        project_info!("User changed password successfully: user_id={}", user_id);

        Ok(())
    }

    #[instrument(skip(self))]
    async fn get_user_info(&self, user_id: i32) -> Result<AppUserInfoOutput, AppAuthError> {
        let user = self
            .user_repository
            .find_by_id(user_id)
            .await?
            .ok_or(AppAuthError::UserNotFound)?;

        Ok(Self::user_info_output(user))
    }

    #[instrument(skip(self, input))]
    async fn update_profile(
        &self,
        user_id: i32,
        input: UpdateProfileInput,
    ) -> Result<AppUserInfoOutput, AppAuthError> {
        let username = Self::normalize_username(&input.username)?;
        let user = self
            .user_repository
            .find_by_id(user_id)
            .await?
            .ok_or(AppAuthError::UserNotFound)?;

        let active_model = TbUserActiveModel {
            id: ActiveValue::Unchanged(user.id),
            username: Set(username.clone()),
            updated_at: Set(Utc::now().naive_utc()),
            ..Default::default()
        };
        self.user_repository.update_user(active_model).await?;

        project_info!(
            "User updated display name: user_id={}, username={}",
            user_id,
            username
        );

        let mut updated = user;
        updated.username = username;
        Ok(Self::user_info_output(updated))
    }

    #[instrument(skip(self))]
    async fn send_verification_code(
        &self,
        target: &str,
        verification_type: VerificationType,
        purpose: VerificationPurpose,
    ) -> Result<(), AppAuthError> {
        self.verification_service
            .send_verification_code(target, verification_type, purpose)
            .await?;

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::AppVerificationError;
    use crate::app::auth_service::ports::{
        MockConfigPort, MockJwtServicePort, MockPasswordServicePort, MockTokenStoragePort,
        MockUserRepositoryPort,
    };
    use crate::app::verification_service::MockTAppVerificationService;
    use mockall::predicate::*;
    use server_config::{JwtConfig, RegistrationConfig};
    use server_core::web::error::ApiError;
    use server_model::entities::sea_orm_active_enums::Status;
    use server_model::entities::tb_user::Model as TbUserModel;

    /// 创建测试用的用户模型
    fn create_test_user(id: i32, status: Status) -> TbUserModel {
        let base_time = chrono::DateTime::UNIX_EPOCH.naive_utc();
        TbUserModel {
            id,
            open_id: Some(format!("openid_{}", id)),
            username: format!("user{}", id),
            password: "hashed_password".to_string(),
            avatar: Some("".to_string()),
            email: Some(format!("user{}@example.com", id)),
            phone_number: Some(format!("138001380{:02}", id)),
            status,
            created_at: base_time,
            updated_at: base_time,
            last_login_at: Some(base_time),

            source: UserSource::SelfRegistered,
            deletion_requested_at: None,
            deletion_effective_at: None,
            deletion_cancelled_at: None,
            deletion_completed_at: None,
            deletion_reason: None,
        }
    }

    /// 创建测试用的 AuthService
    fn create_test_auth_service(
        token_storage: MockTokenStoragePort,
        config: MockConfigPort,
        password_service: MockPasswordServicePort,
        jwt_service: MockJwtServicePort,
        user_repository: MockUserRepositoryPort,
        verification_service: MockTAppVerificationService,
    ) -> AppAuthService {
        AppAuthService::new(
            Box::new(token_storage),
            Box::new(config),
            Box::new(password_service),
            Box::new(jwt_service),
            Box::new(user_repository),
            Arc::new(verification_service),
        )
    }

    #[tokio::test]
    async fn test_register_success_with_email() {
        let mut token_storage = MockTokenStoragePort::new();
        let mut config = MockConfigPort::new();
        let mut password_service = MockPasswordServicePort::new();
        let mut jwt_service = MockJwtServicePort::new();
        let mut user_repository = MockUserRepositoryPort::new();
        let mut verification_service = MockTAppVerificationService::new();

        // 设置预期
        config
            .expect_get_registration_config()
            .times(1)
            .returning(|| Ok(Arc::new(RegistrationConfig::default())));

        user_repository
            .expect_exists_by_email()
            .with(eq("newuser@example.com"))
            .times(1)
            .returning(|_| Ok(false));

        verification_service
            .expect_verify_code()
            .with(
                eq("newuser@example.com"),
                eq(&VerificationType::Email),
                eq("123456"),
            )
            .times(1)
            .returning(|_, _, _| Ok(()));

        password_service
            .expect_hash_password()
            .times(1)
            .returning(|_| Ok("hashed_password".to_string()));

        // 注册即登录：建号后会签发令牌，配置与令牌存储同样要有预期
        config.expect_get_jwt_config().times(1).returning(|| {
            Ok(Arc::new(JwtConfig {
                jwt_secret: "test_secret".to_string(),
                issuer: "test_issuer".to_string(),
                expire: 3600,
                refresh_expire: 86400,
            }))
        });

        jwt_service
            .expect_generate_token()
            .times(1)
            .returning(|_, _, _, _, _| Ok("test_token".to_string()));

        token_storage
            .expect_store_refresh_token()
            .times(1)
            .returning(|_, _, _, _| Ok(()));

        token_storage
            .expect_add_user_refresh_token()
            .times(1)
            .returning(|_, _, _| Ok(()));

        let base_time = chrono::DateTime::UNIX_EPOCH.naive_utc();
        user_repository
            .expect_create_user()
            .times(1)
            .returning(move |_| {
                Ok(TbUserModel {
                    id: 1,
                    open_id: Some("openid_1".to_string()),
                    username: "newuser".to_string(),
                    password: "hashed_password".to_string(),
                    avatar: Some("".to_string()),
                    email: Some("newuser@example.com".to_string()),
                    phone_number: Some("".to_string()),
                    status: Status::Enabled,
                    created_at: base_time,
                    updated_at: base_time,
                    last_login_at: Some(base_time),

                    source: UserSource::SelfRegistered,
                    deletion_requested_at: None,
                    deletion_effective_at: None,
                    deletion_cancelled_at: None,
                    deletion_completed_at: None,
                    deletion_reason: None,
                })
            });

        let service = create_test_auth_service(
            token_storage,
            config,
            password_service,
            jwt_service,
            user_repository,
            verification_service,
        );

        let input = AppRegisterInput {
            username: None,
            password: "password123".to_string(),
            email: Some("newuser@example.com".to_string()),
            phone_number: None,
            verification_code: "123456".to_string(),
        };

        let result = service.register(input).await;
        assert!(result.is_ok());
        let output = result.unwrap();
        assert_eq!(output.user_id, 1);
        assert_eq!(output.username, "newuser");
        // 注册即登录：直接把令牌带回去
        assert_eq!(output.token, "test_token");
        assert_eq!(output.expires_in, 3600);
        assert!(matches!(output.token_type, TokenType::Bearer));
        assert!(!output.refresh_token.is_empty());
    }

    #[tokio::test]
    async fn test_login_success() {
        let mut token_storage = MockTokenStoragePort::new();
        let mut config = MockConfigPort::new();
        let mut password_service = MockPasswordServicePort::new();
        let mut jwt_service = MockJwtServicePort::new();
        let mut user_repository = MockUserRepositoryPort::new();
        let mut verification_service = MockTAppVerificationService::new();

        let test_user = create_test_user(1, Status::Enabled);

        user_repository
            .expect_find_by_identifier()
            .with(eq("user1@example.com"))
            .times(1)
            .returning(move |_| Ok(Some(test_user.clone())));

        password_service
            .expect_verify_password()
            .times(1)
            .returning(|_, _| Ok(true));

        verification_service
            .expect_verify_code()
            .times(1)
            .returning(|_, _, _| Ok(()));

        user_repository
            .expect_update_user()
            .times(1)
            .returning(|_| Ok(()));

        config.expect_get_jwt_config().times(1).returning(|| {
            Ok(Arc::new(JwtConfig {
                jwt_secret: "test_secret".to_string(),
                issuer: "test_issuer".to_string(),
                expire: 3600,
                refresh_expire: 86400,
            }))
        });

        jwt_service
            .expect_generate_token()
            .times(1)
            .returning(|_, _, _, _, _| Ok("test_token".to_string()));

        token_storage
            .expect_store_refresh_token()
            .times(1)
            .returning(|_, _, _, _| Ok(()));

        token_storage
            .expect_add_user_refresh_token()
            .times(1)
            .returning(|_, _, _| Ok(()));

        let service = create_test_auth_service(
            token_storage,
            config,
            password_service,
            jwt_service,
            user_repository,
            verification_service,
        );

        let input = AppLoginInput {
            identifier: "user1@example.com".to_string(),
            password: "password123".to_string(),
            verification_code: "123456".to_string(),
        };

        let result = service.login(input).await;
        assert!(result.is_ok());
        let output = result.unwrap();
        assert_eq!(output.token, "test_token");
        assert_eq!(output.expires_in, 3600);
    }

    #[tokio::test]
    async fn test_login_user_not_found() {
        let token_storage = MockTokenStoragePort::new();
        let config = MockConfigPort::new();
        let password_service = MockPasswordServicePort::new();
        let jwt_service = MockJwtServicePort::new();
        let mut user_repository = MockUserRepositoryPort::new();
        let verification_service = MockTAppVerificationService::new();

        user_repository
            .expect_find_by_identifier()
            .with(eq("nonexistent@example.com"))
            .times(1)
            .returning(|_| Ok(None));

        let service = create_test_auth_service(
            token_storage,
            config,
            password_service,
            jwt_service,
            user_repository,
            verification_service,
        );

        let input = AppLoginInput {
            identifier: "nonexistent@example.com".to_string(),
            password: "password123".to_string(),
            verification_code: "123456".to_string(),
        };

        let result = service.login(input).await;
        assert!(matches!(result, Err(AppAuthError::UserNotFound)));
    }

    #[tokio::test]
    async fn test_login_rejects_username_identifier() {
        let service = create_test_auth_service(
            MockTokenStoragePort::new(),
            MockConfigPort::new(),
            MockPasswordServicePort::new(),
            MockJwtServicePort::new(),
            MockUserRepositoryPort::new(),
            MockTAppVerificationService::new(),
        );

        let result = service
            .login(AppLoginInput {
                identifier: "user1".to_string(),
                password: "password123".to_string(),
                verification_code: "123456".to_string(),
            })
            .await;

        assert!(matches!(result, Err(AppAuthError::InvalidLoginIdentifier)));
    }

    #[tokio::test]
    async fn test_login_wrong_password() {
        let token_storage = MockTokenStoragePort::new();
        let config = MockConfigPort::new();
        let mut password_service = MockPasswordServicePort::new();
        let jwt_service = MockJwtServicePort::new();
        let mut user_repository = MockUserRepositoryPort::new();
        let verification_service = MockTAppVerificationService::new();

        let test_user = create_test_user(1, Status::Enabled);

        user_repository
            .expect_find_by_identifier()
            .with(eq("user1@example.com"))
            .times(1)
            .returning(move |_| Ok(Some(test_user.clone())));

        password_service
            .expect_verify_password()
            .times(1)
            .returning(|_, _| Ok(false));

        let service = create_test_auth_service(
            token_storage,
            config,
            password_service,
            jwt_service,
            user_repository,
            verification_service,
        );

        let input = AppLoginInput {
            identifier: "user1@example.com".to_string(),
            password: "wrongpassword".to_string(),
            verification_code: "123456".to_string(),
        };

        let result = service.login(input).await;
        assert!(matches!(result, Err(AppAuthError::WrongPassword)));
    }

    #[tokio::test]
    async fn test_login_user_disabled() {
        let token_storage = MockTokenStoragePort::new();
        let config = MockConfigPort::new();
        let password_service = MockPasswordServicePort::new();
        let jwt_service = MockJwtServicePort::new();
        let mut user_repository = MockUserRepositoryPort::new();
        let verification_service = MockTAppVerificationService::new();

        let test_user = create_test_user(1, Status::Disabled);

        user_repository
            .expect_find_by_identifier()
            .with(eq("user1@example.com"))
            .times(1)
            .returning(move |_| Ok(Some(test_user.clone())));

        let service = create_test_auth_service(
            token_storage,
            config,
            password_service,
            jwt_service,
            user_repository,
            verification_service,
        );

        let input = AppLoginInput {
            identifier: "user1@example.com".to_string(),
            password: "password123".to_string(),
            verification_code: "123456".to_string(),
        };

        let result = service.login(input).await;
        assert!(matches!(result, Err(AppAuthError::UserDisabled)));
    }

    #[tokio::test]
    async fn test_refresh_token_success() {
        let mut token_storage = MockTokenStoragePort::new();
        let mut config = MockConfigPort::new();
        let password_service = MockPasswordServicePort::new();
        let mut jwt_service = MockJwtServicePort::new();
        let mut user_repository = MockUserRepositoryPort::new();
        let verification_service = MockTAppVerificationService::new();

        let test_user = create_test_user(1, Status::Enabled);

        token_storage
            .expect_get_refresh_token_info()
            .with(eq("valid_refresh_token"))
            .times(1)
            .returning(|_| Ok(Some((1, "user1".to_string(), 86400))));

        user_repository
            .expect_find_by_id()
            .with(eq(1))
            .times(1)
            .returning(move |_| Ok(Some(test_user.clone())));

        token_storage
            .expect_delete_refresh_token()
            .with(eq("valid_refresh_token"))
            .times(1)
            .returning(|_| Ok(()));

        config.expect_get_jwt_config().times(1).returning(|| {
            Ok(Arc::new(JwtConfig {
                jwt_secret: "test_secret".to_string(),
                issuer: "test_issuer".to_string(),
                expire: 3600,
                refresh_expire: 86400,
            }))
        });

        jwt_service
            .expect_generate_token()
            .times(1)
            .returning(|_, _, _, _, _| Ok("new_token".to_string()));

        token_storage
            .expect_store_refresh_token()
            .times(1)
            .returning(|_, _, _, _| Ok(()));

        token_storage
            .expect_add_user_refresh_token()
            .times(1)
            .returning(|_, _, _| Ok(()));

        let service = create_test_auth_service(
            token_storage,
            config,
            password_service,
            jwt_service,
            user_repository,
            verification_service,
        );

        let input = RefreshTokenInput {
            refresh_token: "valid_refresh_token".to_string(),
        };

        let result = service.refresh_token(input).await;
        assert!(result.is_ok());
        let output = result.unwrap();
        assert_eq!(output.token, "new_token");
    }

    #[tokio::test]
    async fn test_refresh_token_invalid() {
        let mut token_storage = MockTokenStoragePort::new();
        let config = MockConfigPort::new();
        let password_service = MockPasswordServicePort::new();
        let jwt_service = MockJwtServicePort::new();
        let user_repository = MockUserRepositoryPort::new();
        let verification_service = MockTAppVerificationService::new();

        token_storage
            .expect_get_refresh_token_info()
            .with(eq("invalid_refresh_token"))
            .times(1)
            .returning(|_| Ok(None));

        let service = create_test_auth_service(
            token_storage,
            config,
            password_service,
            jwt_service,
            user_repository,
            verification_service,
        );

        let input = RefreshTokenInput {
            refresh_token: "invalid_refresh_token".to_string(),
        };

        let result = service.refresh_token(input).await;
        assert!(matches!(result, Err(AppAuthError::InvalidRefreshToken)));
    }

    #[tokio::test]
    async fn test_logout_success() {
        let mut token_storage = MockTokenStoragePort::new();
        let mut config = MockConfigPort::new();
        let password_service = MockPasswordServicePort::new();
        let jwt_service = MockJwtServicePort::new();
        let user_repository = MockUserRepositoryPort::new();
        let verification_service = MockTAppVerificationService::new();

        config.expect_get_jwt_config().times(1).returning(|| {
            Ok(Arc::new(JwtConfig {
                jwt_secret: "test_secret".to_string(),
                issuer: "test_issuer".to_string(),
                expire: 3600,
                refresh_expire: 86400,
            }))
        });

        token_storage
            .expect_blacklist_token()
            .with(eq("access_token"), eq(3600u64))
            .times(1)
            .returning(|_, _| Ok(()));

        token_storage
            .expect_get_user_refresh_tokens()
            .with(eq(1))
            .times(1)
            .returning(|_| {
                Ok(vec![
                    "refresh_token_1".to_string(),
                    "refresh_token_2".to_string(),
                ])
            });

        token_storage
            .expect_delete_refresh_token()
            .times(2)
            .returning(|_| Ok(()));

        token_storage
            .expect_delete_user_refresh_tokens()
            .with(eq(1))
            .times(1)
            .returning(|_| Ok(()));

        let service = create_test_auth_service(
            token_storage,
            config,
            password_service,
            jwt_service,
            user_repository,
            verification_service,
        );

        let result = service.logout(1, "access_token").await;
        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_reset_password_success() {
        let token_storage = MockTokenStoragePort::new();
        let config = MockConfigPort::new();
        let mut password_service = MockPasswordServicePort::new();
        let jwt_service = MockJwtServicePort::new();
        let mut user_repository = MockUserRepositoryPort::new();
        let mut verification_service = MockTAppVerificationService::new();

        let test_user = create_test_user(1, Status::Enabled);

        user_repository
            .expect_find_by_identifier()
            .with(eq("user1@example.com"))
            .times(1)
            .returning(move |_| Ok(Some(test_user.clone())));

        verification_service
            .expect_verify_code()
            .times(1)
            .returning(|_, _, _| Ok(()));

        password_service
            .expect_hash_password()
            .times(1)
            .returning(|_| Ok("new_hashed_password".to_string()));

        user_repository
            .expect_update_user()
            .times(1)
            .returning(|_| Ok(()));

        let service = create_test_auth_service(
            token_storage,
            config,
            password_service,
            jwt_service,
            user_repository,
            verification_service,
        );

        let input = ResetPasswordInput {
            identifier: "user1@example.com".to_string(),
            new_password: "newpassword123".to_string(),
            verification_code: "123456".to_string(),
            verification_type: VerificationType::Email,
        };

        let result = service.reset_password(input).await;
        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_change_password_success() {
        let token_storage = MockTokenStoragePort::new();
        let config = MockConfigPort::new();
        let mut password_service = MockPasswordServicePort::new();
        let jwt_service = MockJwtServicePort::new();
        let mut user_repository = MockUserRepositoryPort::new();
        let verification_service = MockTAppVerificationService::new();

        let test_user = create_test_user(1, Status::Enabled);

        user_repository
            .expect_find_by_id()
            .with(eq(1))
            .times(1)
            .returning(move |_| Ok(Some(test_user.clone())));

        password_service
            .expect_verify_password()
            .times(1)
            .returning(|_, _| Ok(true));

        password_service
            .expect_hash_password()
            .times(1)
            .returning(|_| Ok("new_hashed_password".to_string()));

        user_repository
            .expect_update_user()
            .times(1)
            .returning(|_| Ok(()));

        let service = create_test_auth_service(
            token_storage,
            config,
            password_service,
            jwt_service,
            user_repository,
            verification_service,
        );

        let input = ChangePasswordInput {
            old_password: "oldpassword123".to_string(),
            new_password: "newpassword123".to_string(),
        };

        let result = service.change_password(1, input).await;
        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_change_password_same_password() {
        let token_storage = MockTokenStoragePort::new();
        let config = MockConfigPort::new();
        let mut password_service = MockPasswordServicePort::new();
        let jwt_service = MockJwtServicePort::new();
        let mut user_repository = MockUserRepositoryPort::new();
        let verification_service = MockTAppVerificationService::new();

        let test_user = create_test_user(1, Status::Enabled);

        user_repository
            .expect_find_by_id()
            .with(eq(1))
            .times(1)
            .returning(move |_| Ok(Some(test_user.clone())));

        password_service
            .expect_verify_password()
            .times(1)
            .returning(|_, _| Ok(true));

        let service = create_test_auth_service(
            token_storage,
            config,
            password_service,
            jwt_service,
            user_repository,
            verification_service,
        );

        let input = ChangePasswordInput {
            old_password: "samepassword".to_string(),
            new_password: "samepassword".to_string(),
        };

        let result = service.change_password(1, input).await;
        assert!(matches!(result, Err(AppAuthError::SamePassword)));
    }

    #[tokio::test]
    async fn test_get_user_info_success() {
        let token_storage = MockTokenStoragePort::new();
        let config = MockConfigPort::new();
        let password_service = MockPasswordServicePort::new();
        let jwt_service = MockJwtServicePort::new();
        let mut user_repository = MockUserRepositoryPort::new();
        let verification_service = MockTAppVerificationService::new();

        let test_user = create_test_user(1, Status::Enabled);

        user_repository
            .expect_find_by_id()
            .with(eq(1))
            .times(1)
            .returning(move |_| Ok(Some(test_user.clone())));

        let service = create_test_auth_service(
            token_storage,
            config,
            password_service,
            jwt_service,
            user_repository,
            verification_service,
        );

        let result = service.get_user_info(1).await;
        assert!(result.is_ok());
        let output = result.unwrap();
        assert_eq!(output.user_id, 1);
        assert_eq!(output.username, "user1");
    }

    #[tokio::test]
    async fn test_update_profile_trims_username() {
        let mut user_repository = MockUserRepositoryPort::new();
        let test_user = create_test_user(1, Status::Enabled);

        user_repository
            .expect_find_by_id()
            .with(eq(1))
            .times(1)
            .returning(move |_| Ok(Some(test_user.clone())));
        user_repository
            .expect_update_user()
            .times(1)
            .returning(|_| Ok(()));

        let service = create_test_auth_service(
            MockTokenStoragePort::new(),
            MockConfigPort::new(),
            MockPasswordServicePort::new(),
            MockJwtServicePort::new(),
            user_repository,
            MockTAppVerificationService::new(),
        );

        let output = service
            .update_profile(
                1,
                UpdateProfileInput {
                    username: "  新名字  ".to_string(),
                },
            )
            .await
            .unwrap();

        assert_eq!(output.username, "新名字");
    }

    #[tokio::test]
    async fn test_update_profile_rejects_invalid_username() {
        let service = create_test_auth_service(
            MockTokenStoragePort::new(),
            MockConfigPort::new(),
            MockPasswordServicePort::new(),
            MockJwtServicePort::new(),
            MockUserRepositoryPort::new(),
            MockTAppVerificationService::new(),
        );

        let blank = service
            .update_profile(
                1,
                UpdateProfileInput {
                    username: "   ".to_string(),
                },
            )
            .await;
        assert!(matches!(blank, Err(AppAuthError::InvalidUsername)));

        let too_long = service
            .update_profile(
                1,
                UpdateProfileInput {
                    username: "名".repeat(51),
                },
            )
            .await;
        assert!(matches!(too_long, Err(AppAuthError::InvalidUsername)));
    }

    #[tokio::test]
    async fn test_get_user_info_not_found() {
        let token_storage = MockTokenStoragePort::new();
        let config = MockConfigPort::new();
        let password_service = MockPasswordServicePort::new();
        let jwt_service = MockJwtServicePort::new();
        let mut user_repository = MockUserRepositoryPort::new();
        let verification_service = MockTAppVerificationService::new();

        user_repository
            .expect_find_by_id()
            .with(eq(999))
            .times(1)
            .returning(|_| Ok(None));

        let service = create_test_auth_service(
            token_storage,
            config,
            password_service,
            jwt_service,
            user_repository,
            verification_service,
        );

        let result = service.get_user_info(999).await;
        assert!(matches!(result, Err(AppAuthError::UserNotFound)));
    }

    #[tokio::test]
    async fn test_register_success_with_phone() {
        let mut token_storage = MockTokenStoragePort::new();
        let mut config = MockConfigPort::new();
        let mut password_service = MockPasswordServicePort::new();
        let mut jwt_service = MockJwtServicePort::new();
        let mut user_repository = MockUserRepositoryPort::new();
        let mut verification_service = MockTAppVerificationService::new();

        user_repository
            .expect_exists_by_phone()
            .with(eq("13800138000"))
            .times(1)
            .returning(|_| Ok(false));

        verification_service
            .expect_verify_code()
            .with(eq("13800138000"), eq(&VerificationType::Sms), eq("123456"))
            .times(1)
            .returning(|_, _, _| Ok(()));

        password_service
            .expect_hash_password()
            .times(1)
            .returning(|_| Ok("hashed_password".to_string()));

        // 注册即登录：建号后会签发令牌，配置与令牌存储同样要有预期
        config.expect_get_jwt_config().times(1).returning(|| {
            Ok(Arc::new(JwtConfig {
                jwt_secret: "test_secret".to_string(),
                issuer: "test_issuer".to_string(),
                expire: 3600,
                refresh_expire: 86400,
            }))
        });

        jwt_service
            .expect_generate_token()
            .times(1)
            .returning(|_, _, _, _, _| Ok("test_token".to_string()));

        token_storage
            .expect_store_refresh_token()
            .times(1)
            .returning(|_, _, _, _| Ok(()));

        token_storage
            .expect_add_user_refresh_token()
            .times(1)
            .returning(|_, _, _| Ok(()));

        let base_time = chrono::DateTime::UNIX_EPOCH.naive_utc();
        user_repository
            .expect_create_user()
            .times(1)
            .returning(move |_| {
                Ok(TbUserModel {
                    id: 1,
                    open_id: Some("openid_1".to_string()),
                    username: "用户8000".to_string(),
                    password: "hashed_password".to_string(),
                    avatar: Some("".to_string()),
                    email: Some("".to_string()),
                    phone_number: Some("13800138000".to_string()),
                    status: Status::Enabled,
                    created_at: base_time,
                    updated_at: base_time,
                    last_login_at: Some(base_time),

                    source: UserSource::SelfRegistered,
                    deletion_requested_at: None,
                    deletion_effective_at: None,
                    deletion_cancelled_at: None,
                    deletion_completed_at: None,
                    deletion_reason: None,
                })
            });

        let service = create_test_auth_service(
            token_storage,
            config,
            password_service,
            jwt_service,
            user_repository,
            verification_service,
        );

        let input = AppRegisterInput {
            username: None,
            password: "password123".to_string(),
            email: None,
            phone_number: Some("13800138000".to_string()),
            verification_code: "123456".to_string(),
        };

        let result = service.register(input).await;
        assert!(result.is_ok());
        let output = result.unwrap();
        assert_eq!(output.user_id, 1);
        assert_eq!(output.username, "用户8000");
        // 注册即登录：直接把令牌带回去
        assert_eq!(output.token, "test_token");
        assert_eq!(output.expires_in, 3600);
        assert!(matches!(output.token_type, TokenType::Bearer));
        assert!(!output.refresh_token.is_empty());
    }

    #[tokio::test]
    async fn test_register_email_already_exists() {
        let token_storage = MockTokenStoragePort::new();
        let mut config = MockConfigPort::new();
        let password_service = MockPasswordServicePort::new();
        let jwt_service = MockJwtServicePort::new();
        let mut user_repository = MockUserRepositoryPort::new();
        let verification_service = MockTAppVerificationService::new();

        config
            .expect_get_registration_config()
            .times(1)
            .returning(|| Ok(Arc::new(RegistrationConfig::default())));

        user_repository
            .expect_exists_by_email()
            .with(eq("existing@example.com"))
            .times(1)
            .returning(|_| Ok(true));

        let service = create_test_auth_service(
            token_storage,
            config,
            password_service,
            jwt_service,
            user_repository,
            verification_service,
        );

        let input = AppRegisterInput {
            username: Some("newuser".to_string()),
            password: "password123".to_string(),
            email: Some("existing@example.com".to_string()),
            phone_number: None,
            verification_code: "123456".to_string(),
        };

        let result = service.register(input).await;
        assert!(matches!(result, Err(AppAuthError::UserAlreadyExists)));
    }

    #[test]
    fn test_email_suffix_whitelist_matching() {
        let whitelist = vec!["@Example.COM".to_string(), ".corp.test".to_string()];

        assert!(AppAuthService::is_email_suffix_allowed(
            "user@example.com",
            &whitelist
        ));
        assert!(AppAuthService::is_email_suffix_allowed(
            "user@mail.example.com",
            &whitelist
        ));
        assert!(AppAuthService::is_email_suffix_allowed(
            "user@dev.corp.test",
            &whitelist
        ));
        assert!(!AppAuthService::is_email_suffix_allowed(
            "user@notexample.com",
            &whitelist
        ));
        assert!(!AppAuthService::is_email_suffix_allowed(
            "user@blocked.test",
            &whitelist
        ));
        assert!(AppAuthService::is_email_suffix_allowed(
            "user@any.test",
            &[]
        ));
    }

    #[tokio::test]
    async fn test_register_rejects_disallowed_email_suffix() {
        let token_storage = MockTokenStoragePort::new();
        let mut config = MockConfigPort::new();
        let password_service = MockPasswordServicePort::new();
        let jwt_service = MockJwtServicePort::new();
        let user_repository = MockUserRepositoryPort::new();
        let verification_service = MockTAppVerificationService::new();

        config
            .expect_get_registration_config()
            .times(1)
            .returning(|| {
                Ok(Arc::new(RegistrationConfig {
                    email_suffix_whitelist: vec!["allowed.test".to_string()],
                }))
            });

        let service = create_test_auth_service(
            token_storage,
            config,
            password_service,
            jwt_service,
            user_repository,
            verification_service,
        );

        let input = AppRegisterInput {
            username: Some("blocked".to_string()),
            password: "password123".to_string(),
            email: Some("user@blocked.test".to_string()),
            phone_number: None,
            verification_code: "123456".to_string(),
        };

        let result = service.register(input).await;
        let error = result.expect_err("不在白名单内的邮箱后缀应拒绝注册");
        assert!(matches!(error, AppAuthError::EmailSuffixNotAllowed));
        assert_eq!(error.code(), 2019);
        assert_eq!(error.message(), "该邮箱后缀不允许注册");
    }

    #[tokio::test]
    async fn test_register_phone_already_exists() {
        let token_storage = MockTokenStoragePort::new();
        let config = MockConfigPort::new();
        let password_service = MockPasswordServicePort::new();
        let jwt_service = MockJwtServicePort::new();
        let mut user_repository = MockUserRepositoryPort::new();
        let verification_service = MockTAppVerificationService::new();

        user_repository
            .expect_exists_by_phone()
            .with(eq("13800138000"))
            .times(1)
            .returning(|_| Ok(true));

        let service = create_test_auth_service(
            token_storage,
            config,
            password_service,
            jwt_service,
            user_repository,
            verification_service,
        );

        let input = AppRegisterInput {
            username: Some("newuser".to_string()),
            password: "password123".to_string(),
            email: None,
            phone_number: Some("13800138000".to_string()),
            verification_code: "123456".to_string(),
        };

        let result = service.register(input).await;
        assert!(matches!(result, Err(AppAuthError::UserAlreadyExists)));
    }

    #[tokio::test]
    async fn test_login_user_banned() {
        let token_storage = MockTokenStoragePort::new();
        let config = MockConfigPort::new();
        let password_service = MockPasswordServicePort::new();
        let jwt_service = MockJwtServicePort::new();
        let mut user_repository = MockUserRepositoryPort::new();
        let verification_service = MockTAppVerificationService::new();

        let test_user = create_test_user(1, Status::Banned);

        user_repository
            .expect_find_by_identifier()
            .with(eq("user1@example.com"))
            .times(1)
            .returning(move |_| Ok(Some(test_user.clone())));

        let service = create_test_auth_service(
            token_storage,
            config,
            password_service,
            jwt_service,
            user_repository,
            verification_service,
        );

        let input = AppLoginInput {
            identifier: "user1@example.com".to_string(),
            password: "password123".to_string(),
            verification_code: "123456".to_string(),
        };

        let result = service.login(input).await;
        assert!(matches!(result, Err(AppAuthError::UserDisabled)));
    }

    #[tokio::test]
    async fn test_login_verification_code_invalid() {
        let token_storage = MockTokenStoragePort::new();
        let config = MockConfigPort::new();
        let mut password_service = MockPasswordServicePort::new();
        let jwt_service = MockJwtServicePort::new();
        let mut user_repository = MockUserRepositoryPort::new();
        let mut verification_service = MockTAppVerificationService::new();

        let test_user = create_test_user(1, Status::Enabled);

        user_repository
            .expect_find_by_identifier()
            .with(eq("user1@example.com"))
            .times(1)
            .returning(move |_| Ok(Some(test_user.clone())));

        password_service
            .expect_verify_password()
            .times(1)
            .returning(|_, _| Ok(true));

        verification_service
            .expect_verify_code()
            .times(1)
            .returning(|_, _, _| Err(AppVerificationError::InvalidVerificationCode));

        let service = create_test_auth_service(
            token_storage,
            config,
            password_service,
            jwt_service,
            user_repository,
            verification_service,
        );

        let input = AppLoginInput {
            identifier: "user1@example.com".to_string(),
            password: "password123".to_string(),
            verification_code: "wrong_code".to_string(),
        };

        let result = service.login(input).await;
        assert!(matches!(result, Err(AppAuthError::Other(_))));
    }

    #[tokio::test]
    async fn test_login_email_unbound() {
        let token_storage = MockTokenStoragePort::new();
        let config = MockConfigPort::new();
        let mut password_service = MockPasswordServicePort::new();
        let jwt_service = MockJwtServicePort::new();
        let mut user_repository = MockUserRepositoryPort::new();
        let verification_service = MockTAppVerificationService::new();

        let mut test_user = create_test_user(1, Status::Enabled);
        test_user.email = Some("".to_string());
        test_user.phone_number = Some("13800138001".to_string());

        user_repository
            .expect_find_by_identifier()
            .with(eq("user1@example.com"))
            .times(1)
            .returning(move |_| Ok(Some(test_user.clone())));

        password_service
            .expect_verify_password()
            .times(1)
            .returning(|_, _| Ok(true));

        let service = create_test_auth_service(
            token_storage,
            config,
            password_service,
            jwt_service,
            user_repository,
            verification_service,
        );

        let input = AppLoginInput {
            identifier: "user1@example.com".to_string(),
            password: "password123".to_string(),
            verification_code: "123456".to_string(),
        };

        let result = service.login(input).await;
        assert!(matches!(result, Err(AppAuthError::EmailUnbound)));
    }

    #[tokio::test]
    async fn test_login_phone_unbound() {
        let token_storage = MockTokenStoragePort::new();
        let config = MockConfigPort::new();
        let mut password_service = MockPasswordServicePort::new();
        let jwt_service = MockJwtServicePort::new();
        let mut user_repository = MockUserRepositoryPort::new();
        let verification_service = MockTAppVerificationService::new();

        let mut test_user = create_test_user(1, Status::Enabled);
        test_user.phone_number = Some("".to_string());
        test_user.email = Some("user1@example.com".to_string());

        user_repository
            .expect_find_by_identifier()
            .with(eq("13800138001"))
            .times(1)
            .returning(move |_| Ok(Some(test_user.clone())));

        password_service
            .expect_verify_password()
            .times(1)
            .returning(|_, _| Ok(true));

        let service = create_test_auth_service(
            token_storage,
            config,
            password_service,
            jwt_service,
            user_repository,
            verification_service,
        );

        let input = AppLoginInput {
            identifier: "13800138001".to_string(),
            password: "password123".to_string(),
            verification_code: "123456".to_string(),
        };

        let result = service.login(input).await;
        assert!(matches!(result, Err(AppAuthError::PhoneUnbound)));
    }

    #[tokio::test]
    async fn test_refresh_token_user_banned() {
        let mut token_storage = MockTokenStoragePort::new();
        let config = MockConfigPort::new();
        let password_service = MockPasswordServicePort::new();
        let jwt_service = MockJwtServicePort::new();
        let mut user_repository = MockUserRepositoryPort::new();
        let verification_service = MockTAppVerificationService::new();

        let test_user = create_test_user(1, Status::Banned);

        token_storage
            .expect_get_refresh_token_info()
            .with(eq("valid_refresh_token"))
            .times(1)
            .returning(|_| Ok(Some((1, "user1".to_string(), 86400))));

        user_repository
            .expect_find_by_id()
            .with(eq(1))
            .times(1)
            .returning(move |_| Ok(Some(test_user.clone())));

        let service = create_test_auth_service(
            token_storage,
            config,
            password_service,
            jwt_service,
            user_repository,
            verification_service,
        );

        let input = RefreshTokenInput {
            refresh_token: "valid_refresh_token".to_string(),
        };

        let result = service.refresh_token(input).await;
        assert!(matches!(result, Err(AppAuthError::UserDisabled)));
    }

    #[tokio::test]
    async fn test_reset_password_user_not_found() {
        let token_storage = MockTokenStoragePort::new();
        let config = MockConfigPort::new();
        let password_service = MockPasswordServicePort::new();
        let jwt_service = MockJwtServicePort::new();
        let mut user_repository = MockUserRepositoryPort::new();
        let verification_service = MockTAppVerificationService::new();

        user_repository
            .expect_find_by_identifier()
            .with(eq("nonexistent@example.com"))
            .times(1)
            .returning(|_| Ok(None));

        let service = create_test_auth_service(
            token_storage,
            config,
            password_service,
            jwt_service,
            user_repository,
            verification_service,
        );

        let input = ResetPasswordInput {
            identifier: "nonexistent@example.com".to_string(),
            new_password: "newpassword123".to_string(),
            verification_code: "123456".to_string(),
            verification_type: VerificationType::Email,
        };

        let result = service.reset_password(input).await;
        assert!(matches!(result, Err(AppAuthError::UserNotFound)));
    }

    #[tokio::test]
    async fn test_reset_password_email_unbound() {
        let token_storage = MockTokenStoragePort::new();
        let config = MockConfigPort::new();
        let password_service = MockPasswordServicePort::new();
        let jwt_service = MockJwtServicePort::new();
        let mut user_repository = MockUserRepositoryPort::new();
        let verification_service = MockTAppVerificationService::new();

        let mut test_user = create_test_user(1, Status::Enabled);
        test_user.email = Some("".to_string());
        test_user.phone_number = Some("".to_string());

        user_repository
            .expect_find_by_identifier()
            .with(eq("user1@example.com"))
            .times(1)
            .returning(move |_| Ok(Some(test_user.clone())));

        let service = create_test_auth_service(
            token_storage,
            config,
            password_service,
            jwt_service,
            user_repository,
            verification_service,
        );

        let input = ResetPasswordInput {
            identifier: "user1@example.com".to_string(),
            new_password: "newpassword123".to_string(),
            verification_code: "123456".to_string(),
            verification_type: VerificationType::Email,
        };

        let result = service.reset_password(input).await;
        assert!(matches!(result, Err(AppAuthError::EmailUnbound)));
    }

    #[tokio::test]
    async fn test_change_password_user_not_found() {
        let token_storage = MockTokenStoragePort::new();
        let config = MockConfigPort::new();
        let password_service = MockPasswordServicePort::new();
        let jwt_service = MockJwtServicePort::new();
        let mut user_repository = MockUserRepositoryPort::new();
        let verification_service = MockTAppVerificationService::new();

        user_repository
            .expect_find_by_id()
            .with(eq(999))
            .times(1)
            .returning(|_| Ok(None));

        let service = create_test_auth_service(
            token_storage,
            config,
            password_service,
            jwt_service,
            user_repository,
            verification_service,
        );

        let input = ChangePasswordInput {
            old_password: "oldpassword123".to_string(),
            new_password: "newpassword123".to_string(),
        };

        let result = service.change_password(999, input).await;
        assert!(matches!(result, Err(AppAuthError::UserNotFound)));
    }

    #[tokio::test]
    async fn test_change_password_wrong_old_password() {
        let token_storage = MockTokenStoragePort::new();
        let config = MockConfigPort::new();
        let mut password_service = MockPasswordServicePort::new();
        let jwt_service = MockJwtServicePort::new();
        let mut user_repository = MockUserRepositoryPort::new();
        let verification_service = MockTAppVerificationService::new();

        let test_user = create_test_user(1, Status::Enabled);

        user_repository
            .expect_find_by_id()
            .with(eq(1))
            .times(1)
            .returning(move |_| Ok(Some(test_user.clone())));

        password_service
            .expect_verify_password()
            .times(1)
            .returning(|_, _| Ok(false));

        let service = create_test_auth_service(
            token_storage,
            config,
            password_service,
            jwt_service,
            user_repository,
            verification_service,
        );

        let input = ChangePasswordInput {
            old_password: "wrongpassword".to_string(),
            new_password: "newpassword123".to_string(),
        };

        let result = service.change_password(1, input).await;
        assert!(matches!(result, Err(AppAuthError::WrongPassword)));
    }
}
