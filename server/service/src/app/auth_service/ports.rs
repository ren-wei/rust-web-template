//! auth_service 的端口（抽象接口）定义
//! 用于依赖隔离，将外部依赖抽象为 trait

use async_trait::async_trait;
use redis::RedisError;
use server_config::{
    JwtConfig,
    model::{RegistrationConfig, VerificationConfig},
};
use server_core::web::jwt::JwtError;
use server_model::entities::tb_user::{ActiveModel as TbUserActiveModel, Model as TbUserModel};
use std::sync::Arc;

use crate::app::{AppVerificationError, auth_service::AppAuthError};

/// Token 存储端口 - 抽象 Redis 操作
#[cfg_attr(test, mockall::automock)]
#[async_trait]
pub trait TokenStoragePort: Send + Sync {
    /// 存储刷新令牌
    async fn store_refresh_token(
        &self,
        token: &str,
        user_id: i32,
        username: &str,
        expire_seconds: u64,
    ) -> Result<(), RedisError>;

    /// 获取刷新令牌信息
    async fn get_refresh_token_info(
        &self,
        token: &str,
    ) -> Result<Option<(i32, String, i64)>, RedisError>;

    /// 删除刷新令牌
    async fn delete_refresh_token(&self, token: &str) -> Result<(), RedisError>;

    /// 将 Token 加入黑名单
    async fn blacklist_token(&self, token: &str, expire_seconds: u64) -> Result<(), RedisError>;

    /// 检查 Token 是否在黑名单中
    async fn is_token_blacklisted(&self, token: &str) -> Result<bool, RedisError>;

    /// 添加用户刷新令牌到集合
    async fn add_user_refresh_token(
        &self,
        user_id: i32,
        token: &str,
        expire_seconds: u64,
    ) -> Result<(), RedisError>;

    /// 获取用户的所有刷新令牌
    async fn get_user_refresh_tokens(&self, user_id: i32) -> Result<Vec<String>, RedisError>;

    /// 删除用户的所有刷新令牌
    async fn delete_user_refresh_tokens(&self, user_id: i32) -> Result<(), RedisError>;
}

/// 配置端口 - 抽象配置获取
#[cfg_attr(test, mockall::automock)]
#[async_trait]
pub trait ConfigPort: Send + Sync {
    /// 获取 JWT 配置
    async fn get_jwt_config(&self) -> Result<Arc<JwtConfig>, JwtError>;

    /// 获取验证码配置
    async fn get_verification_config(
        &self,
    ) -> Result<Arc<VerificationConfig>, AppVerificationError>;

    /// 获取前台用户注册策略
    async fn get_registration_config(&self) -> Result<Arc<RegistrationConfig>, AppAuthError>;
}

/// 密码服务端口 - 抽象密码操作
#[cfg_attr(test, mockall::automock)]
pub trait PasswordServicePort: Send + Sync {
    /// 哈希密码
    fn hash_password(
        &self,
        password: &[u8],
    ) -> Result<String, Box<dyn std::error::Error + Send + Sync>>;

    /// 验证密码
    fn verify_password(
        &self,
        password: &[u8],
        hash: &str,
    ) -> Result<bool, Box<dyn std::error::Error + Send + Sync>>;
}

/// JWT 服务端口 - 抽象 JWT 操作
#[cfg_attr(test, mockall::automock)]
#[async_trait]
pub trait JwtServicePort: Send + Sync {
    /// 生成 Token
    async fn generate_token(
        &self,
        user_id: &str,
        audience: &str,
        username: &str,
        roles: Vec<String>,
        domain: &str,
    ) -> Result<String, Box<dyn std::error::Error + Send + Sync>>;
}

/// 用户仓储端口 - 抽象用户数据访问
#[cfg_attr(test, mockall::automock)]
#[async_trait]
pub trait UserRepositoryPort: Send + Sync {
    /// 根据 ID 查找用户
    async fn find_by_id(&self, user_id: i32) -> Result<Option<TbUserModel>, AppAuthError>;

    /// 根据邮箱查找用户
    async fn find_by_email(&self, email: &str) -> Result<Option<TbUserModel>, AppAuthError>;

    /// 根据手机号查找用户
    async fn find_by_phone(&self, phone: &str) -> Result<Option<TbUserModel>, AppAuthError>;

    /// 根据登录标识查找用户（邮箱/手机号）
    async fn find_by_identifier(
        &self,
        identifier: &str,
    ) -> Result<Option<TbUserModel>, AppAuthError>;

    /// 创建用户
    async fn create_user(&self, user: TbUserActiveModel) -> Result<TbUserModel, AppAuthError>;

    /// 更新用户
    async fn update_user(&self, user: TbUserActiveModel) -> Result<(), AppAuthError>;

    /// 检查邮箱是否存在
    async fn exists_by_email(&self, email: &str) -> Result<bool, AppAuthError>;

    /// 检查手机号是否存在
    async fn exists_by_phone(&self, phone: &str) -> Result<bool, AppAuthError>;
}
