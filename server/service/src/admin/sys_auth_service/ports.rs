//! 系统认证服务端口定义
//! 使用端口-适配器模式进行依赖隔离

use async_trait::async_trait;
use chrono::NaiveDateTime;
use server_model::entities::sys_menu::Model as SysMenuModel;

use super::errors::AuthError;

/// 同一 IP 与账号组合在窗口期内允许的连续失败次数
pub const LOGIN_FAIL_LIMIT: u32 = 5;

/// 失败计数窗口期（秒），窗口内累计达到阈值即锁定
pub const LOGIN_FAIL_WINDOW_SECS: u64 = 15 * 60;

/// 登录锁定持续时间（秒）
pub const LOGIN_LOCK_SECS: u64 = 15 * 60;

/// 刷新令牌对应的账号信息
#[derive(Debug, Clone)]
pub struct RefreshTokenRecord {
    pub user_id: String,
    pub username: String,
    pub domain: String,
}

/// 轮换刷新令牌时写入的新令牌记录
#[derive(Debug, Clone)]
pub struct RotateRefreshTokenInput {
    pub user_id: String,
    pub username: String,
    pub domain: String,
    pub access_token: String,
    pub refresh_token: String,
    pub client_ip: String,
    pub client_port: Option<i32>,
    pub address: String,
    pub user_agent: String,
    pub request_id: String,
    pub login_type: String,
}

/// 后台登录失败锁定端口
#[cfg_attr(test, mockall::automock)]
#[async_trait]
pub trait LoginAttemptPort: Send + Sync {
    /// 指定 IP 与账号的组合还剩多少秒解锁；未锁定时返回 None
    async fn lock_remaining_secs(&self, client_ip: &str, identifier: &str) -> Option<u64>;

    /// 记录一次失败；达到阈值并创建锁定时返回剩余锁定秒数
    async fn record_failure(&self, client_ip: &str, identifier: &str) -> Option<u64>;

    /// 登录成功后清除失败计数与锁定标记
    async fn clear(&self, client_ip: &str, identifier: &str);
}

/// 系统认证数据端口
#[cfg_attr(test, mockall::automock)]
#[async_trait]
pub trait SysAuthRepositoryPort: Send + Sync {
    /// 根据用户名查询用户，并附带补查的域名称（域缺失时为空字符串）
    ///
    /// 用户名全局唯一，且系统已收敛为单域，因此不再按域过滤。
    async fn find_user(
        &self,
        identifier: &str,
    ) -> Result<Option<(server_model::entities::sys_user::Model, String)>, AuthError>;

    /// 按用户 ID 查询账号
    async fn find_user_by_id(
        &self,
        user_id: i32,
    ) -> Result<Option<server_model::entities::sys_user::Model>, AuthError>;

    /// 查询用户拥有的角色编码
    async fn find_role_codes_by_user_id(&self, user_id: i32) -> Result<Vec<String>, AuthError>;

    /// 查询未过期且仍处于 ACTIVE 状态的刷新令牌
    async fn find_active_refresh_token(
        &self,
        refresh_token: &str,
        not_before: NaiveDateTime,
    ) -> Result<Option<RefreshTokenRecord>, AuthError>;

    /// 原子地把旧刷新令牌标记为已刷新并写入新令牌；旧令牌已被使用时返回 false
    async fn rotate_refresh_token(
        &self,
        old_refresh_token: &str,
        input: RotateRefreshTokenInput,
    ) -> Result<bool, AuthError>;

    /// 根据角色编码查询角色 ID
    async fn find_role_ids_by_codes(&self, role_codes: &[String]) -> Result<Vec<i32>, AuthError>;

    /// 根据角色 ID（字符串）与域查询已分配的菜单 ID
    async fn find_menu_ids_by_role_ids(
        &self,
        role_ids: &[String],
        domain: &str,
    ) -> Result<Vec<i32>, AuthError>;

    /// 根据菜单 ID 查询启用的菜单并按序号升序返回
    async fn find_menus_by_ids(&self, menu_ids: &[i32]) -> Result<Vec<SysMenuModel>, AuthError>;
}
