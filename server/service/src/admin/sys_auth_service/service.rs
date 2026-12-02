//! 系统认证服务实现
//! 使用依赖注入模式，通过端口抽象外部依赖

use std::any::Any;
use std::sync::Arc;

use async_trait::async_trait;
use chrono::{Duration, Local};
use server_constant::definition::{
    Audience,
    consts::{BUILT_IN_DOMAIN_CODE, SystemEvent},
};
use server_core::web::{auth::Claims, jwt::JwtUtils};
use server_global::{global, project_error, project_info, project_warn};
use server_model::entities::sea_orm_active_enums::Status;
use server_utils::{SecureUtil, TreeBuilder};
use tracing::instrument;
use ulid::Ulid;

use super::context::LoginContext;
use super::errors::{AuthError, EventError};
use super::input::{LoginInput, RefreshTokenInput};
use super::output::{AuthOutput, UserRoute, UserWithDomainAndOrgOutput};
use super::ports::{LoginAttemptPort, RotateRefreshTokenInput, SysAuthRepositoryPort};
use crate::admin::event_handlers::auth_event_handler::{AuthEvent, AuthEventHandler, LoginResult};
use crate::admin::sys_menu_service::output::{MenuRoute, RouteMeta};
use crate::helper::config_helper;

/// 系统认证服务 Trait
#[async_trait]
pub trait TAuthService: Send + Sync {
    /// 账号密码登录
    async fn pwd_login(
        &self,
        input: LoginInput,
        context: LoginContext,
    ) -> Result<AuthOutput, AuthError>;

    /// 使用刷新令牌换取新的访问令牌与刷新令牌
    async fn refresh_token(
        &self,
        input: RefreshTokenInput,
        context: LoginContext,
    ) -> Result<AuthOutput, AuthError>;

    /// 获取用户路由
    async fn get_user_routes(
        &self,
        role_codes: &[String],
        domain: &str,
    ) -> Result<UserRoute, AuthError>;
}

/// 依赖注入的系统认证服务
#[derive(Clone)]
pub struct SysAuthService {
    auth_repo: Arc<dyn SysAuthRepositoryPort>,
    login_attempt: Arc<dyn LoginAttemptPort>,
}

impl SysAuthService {
    /// 创建新的系统认证服务实例
    pub fn new(
        auth_repo: Box<dyn SysAuthRepositoryPort>,
        login_attempt: Box<dyn LoginAttemptPort>,
    ) -> Self {
        Self {
            auth_repo: Arc::from(auth_repo),
            login_attempt: Arc::from(login_attempt),
        }
    }

    /// 验证用户身份
    async fn verify_user(
        &self,
        identifier: &str,
        password: &str,
        domain: &str,
    ) -> Result<(UserWithDomainAndOrgOutput, Vec<String>), AuthError> {
        let (sys_user, domain_name) =
            self.auth_repo.find_user(identifier).await?.ok_or_else(|| {
                project_warn!("User not found: username={}, domain={}", identifier, domain);
                AuthError::UserNotFound
            })?;

        let status = sys_user.status.clone();

        // 系统已收敛为单域：令牌与菜单统一按内置域鉴权，账号行上的历史域值不再参与
        let domain_code = BUILT_IN_DOMAIN_CODE.to_string();
        let user = UserWithDomainAndOrgOutput {
            id: sys_user.id.to_string(),
            domain: domain_code.clone(),
            username: sys_user.username,
            password: sys_user.password,
            nick_name: sys_user.nick_name,
            avatar: sys_user.avatar,
            domain_code,
            domain_name,
        };

        // 验证密码
        if !SecureUtil::verify_password(password.as_bytes(), &user.password).map_err(|e| {
            project_error!(
                "Password verification failed: username={}, domain={}, error={}",
                identifier,
                domain,
                e
            );
            AuthError::AuthenticationFailed
        })? {
            project_warn!(
                "Incorrect password: username={}, domain={}",
                identifier,
                domain
            );
            return Err(AuthError::WrongPassword);
        }

        // 密码校验通过后再判断状态：未认证的请求不该探测出账号是否被停用
        Self::check_user_status(&status)?;

        // 获取角色
        let user_id_i32: i32 = user.id.parse().map_err(|_| {
            project_warn!("Invalid user ID: user_id={}", user.id);
            AuthError::UserNotFound
        })?;
        let role_codes = self
            .auth_repo
            .find_role_codes_by_user_id(user_id_i32)
            .await?;

        Ok((user, role_codes))
    }

    /// 只有启用状态的账号可以登录
    fn check_user_status(status: &Status) -> Result<(), AuthError> {
        match status {
            Status::Enabled => Ok(()),
            Status::Disabled | Status::Banned => {
                project_warn!("Account status does not allow login: status={:?}", status);
                Err(AuthError::UserDisabled)
            },
        }
    }

    /// 发送登录事件（异步写入登录日志与令牌）
    async fn send_login_event(
        &self,
        user: &UserWithDomainAndOrgOutput,
        auth_output: &AuthOutput,
        context: &LoginContext,
    ) {
        let auth_event = AuthEvent {
            user_id: user.id.clone(),
            username: user.username.clone(),
            domain: user.domain_code.clone(),
            access_token: Some(auth_output.token.clone()),
            refresh_token: Some(auth_output.refresh_token.clone()),
            client_ip: context.client_ip.clone(),
            client_port: context.client_port,
            address: context.address.clone(),
            user_agent: context.user_agent.clone(),
            request_id: context.request_id.clone(),
            login_type: context.login_type.clone(),
            result: LoginResult::Success,
            fail_reason: None,
        };

        global::send_dyn_event(
            SystemEvent::AuthLoggedInEvent.as_ref(),
            Box::new(auth_event),
        );
    }

    /// 发送登录失败事件（异步写入登录日志）
    async fn send_login_failure_event(
        &self,
        identifier: &str,
        reason: &str,
        context: &LoginContext,
    ) {
        let auth_event = AuthEvent {
            user_id: String::new(),
            username: identifier.to_string(),
            domain: context.domain.clone(),
            access_token: None,
            refresh_token: None,
            client_ip: context.client_ip.clone(),
            client_port: context.client_port,
            address: context.address.clone(),
            user_agent: context.user_agent.clone(),
            request_id: context.request_id.clone(),
            login_type: context.login_type.clone(),
            result: LoginResult::Failed,
            fail_reason: Some(reason.to_string()),
        };

        global::send_dyn_event(
            SystemEvent::AuthLoggedInEvent.as_ref(),
            Box::new(auth_event),
        );
    }

    /// 登录安全检查：当前 IP 与账号组合处于锁定期时直接拒绝
    async fn check_login_security(
        &self,
        identifier: &str,
        client_ip: &str,
    ) -> Result<(), AuthError> {
        if let Some(retry_after_seconds) = self
            .login_attempt
            .lock_remaining_secs(client_ip, identifier)
            .await
        {
            project_error!(
                "Password login rejected by lockout: identifier={}, ip={}, retry_after_secs={}",
                identifier,
                client_ip,
                retry_after_seconds
            );
            return Err(AuthError::TooManyAttempts {
                retry_after_seconds,
            });
        }
        Ok(())
    }

    /// 记录一次凭证类失败；达到阈值时返回锁定错误
    async fn record_login_failure(
        &self,
        identifier: &str,
        client_ip: &str,
        error: AuthError,
    ) -> AuthError {
        let counts_as_failure = matches!(
            error,
            AuthError::UserNotFound | AuthError::WrongPassword | AuthError::AuthenticationFailed
        );

        if !counts_as_failure {
            return error;
        }

        if let Some(retry_after_seconds) = self
            .login_attempt
            .record_failure(client_ip, identifier)
            .await
        {
            project_error!(
                "Password login locked after too many failures: identifier={}, ip={}, retry_after_secs={}",
                identifier,
                client_ip,
                retry_after_seconds
            );
            return AuthError::TooManyAttempts {
                retry_after_seconds,
            };
        }

        error
    }

    /// 登录成功后清除该 IP 与账号的失败计数
    async fn clear_login_failures(&self, identifier: &str, client_ip: &str) {
        self.login_attempt.clear(client_ip, identifier).await;
    }
}

#[async_trait]
impl TAuthService for SysAuthService {
    #[instrument(skip(self, input), fields(username = %input.identifier, domain = %context.domain))]
    async fn pwd_login(
        &self,
        input: LoginInput,
        context: LoginContext,
    ) -> Result<AuthOutput, AuthError> {
        self.check_login_security(&input.identifier, &context.client_ip)
            .await?;

        // 验证用户并获取角色；失败时同样写入登录日志（审计需要）
        let (user, role_codes) = match self
            .verify_user(&input.identifier, &input.password, &context.domain)
            .await
        {
            Ok(result) => result,
            Err(err) => {
                project_error!(
                    "Password login failed: identifier={}, domain={}, reason={}",
                    input.identifier,
                    context.domain,
                    err
                );
                self.send_login_failure_event(&input.identifier, &err.to_string(), &context)
                    .await;
                let err = self
                    .record_login_failure(&input.identifier, &context.client_ip, err)
                    .await;
                return Err(err);
            },
        };

        self.clear_login_failures(&input.identifier, &context.client_ip)
            .await;

        // 生成认证输出
        let auth_output = generate_auth_output(
            user.id.clone(),
            user.username.clone(),
            role_codes,
            user.domain_code.clone(),
            None,
            context.audience,
        )
        .await?;

        // 发送认证事件
        self.send_login_event(&user, &auth_output, &context).await;

        Ok(auth_output)
    }

    #[instrument(skip(self, input, context))]
    async fn refresh_token(
        &self,
        input: RefreshTokenInput,
        context: LoginContext,
    ) -> Result<AuthOutput, AuthError> {
        let jwt_config = config_helper::get_jwt_config()
            .await
            .map_err(|_| AuthError::TokenGeneration("JWT 配置未初始化".to_string()))?;
        let not_before = Local::now().naive_local() - Duration::seconds(jwt_config.refresh_expire);

        // 先校验刷新令牌，再生成新令牌，最后原子轮换；旧令牌被并发使用时轮换会失败
        let token_record = self
            .auth_repo
            .find_active_refresh_token(&input.refresh_token, not_before)
            .await?
            .ok_or_else(|| {
                project_warn!("Refresh token invalid or expired");
                AuthError::InvalidRefreshToken
            })?;

        let user_id: i32 = token_record.user_id.parse().map_err(|_| {
            project_warn!(
                "Invalid user ID in refresh token: user_id={}",
                token_record.user_id
            );
            AuthError::InvalidRefreshToken
        })?;
        let user = self
            .auth_repo
            .find_user_by_id(user_id)
            .await?
            .ok_or(AuthError::UserNotFound)?;

        Self::check_user_status(&user.status)?;

        let role_codes = self.auth_repo.find_role_codes_by_user_id(user_id).await?;
        let auth_output = generate_auth_output(
            user.id.to_string(),
            user.username.clone(),
            role_codes,
            BUILT_IN_DOMAIN_CODE.to_string(),
            None,
            context.audience,
        )
        .await?;

        let rotated = self
            .auth_repo
            .rotate_refresh_token(
                &input.refresh_token,
                RotateRefreshTokenInput {
                    user_id: user.id.to_string(),
                    username: user.username.clone(),
                    domain: BUILT_IN_DOMAIN_CODE.to_string(),
                    access_token: auth_output.token.clone(),
                    refresh_token: auth_output.refresh_token.clone(),
                    client_ip: context.client_ip,
                    client_port: context.client_port,
                    address: context.address,
                    user_agent: context.user_agent,
                    request_id: context.request_id,
                    login_type: context.login_type,
                },
            )
            .await?;
        if !rotated {
            project_warn!("Refresh token already used or revoked");
            return Err(AuthError::InvalidRefreshToken);
        }

        project_info!(
            "Token refreshed: user_id={}, username={}",
            user.id,
            user.username
        );

        Ok(auth_output)
    }

    #[instrument(skip(self), fields(roles = ?role_codes, domain = %domain))]
    async fn get_user_routes(
        &self,
        role_codes: &[String],
        domain: &str,
    ) -> Result<UserRoute, AuthError> {
        if role_codes.is_empty() {
            return Ok(UserRoute {
                routes: vec![],
                home: "/home".to_string(),
            });
        }

        // 先查询角色ID
        let role_ids = self.auth_repo.find_role_ids_by_codes(role_codes).await?;

        // sys_role_menu.role_id 以字符串存储角色ID，需转换后匹配
        let role_id_strs: Vec<String> = role_ids.iter().map(|id| id.to_string()).collect();

        if role_id_strs.is_empty() {
            return Ok(UserRoute {
                routes: vec![],
                home: "home".to_string(),
            });
        }

        // 再查询菜单ID
        let menu_ids = self
            .auth_repo
            .find_menu_ids_by_role_ids(&role_id_strs, domain)
            .await?;

        let menus = self.auth_repo.find_menus_by_ids(&menu_ids).await?;

        let menu_routes: Vec<MenuRoute> = menus
            .into_iter()
            .map(|menu| MenuRoute {
                name: menu.route_name,
                path: menu.route_path,
                component: menu.component,
                meta: RouteMeta {
                    title: menu.menu_name,
                    i18n_key: menu.i18n_key,
                    keep_alive: menu.keep_alive,
                    constant: menu.constant,
                    icon: menu.icon,
                    order: menu.sequence,
                    href: menu.href,
                    hide_in_menu: menu.hide_in_menu,
                    active_menu: menu.active_menu,
                    multi_tab: menu.multi_tab,
                },
                children: Some(vec![]),
                id: menu.id,
                pid: menu.pid,
            })
            .collect();

        let menu_routes_ref = menu_routes.clone();

        let routes = TreeBuilder::build(
            menu_routes,
            |route| route.name.clone(),
            |route| {
                if route.pid == "0" {
                    None
                } else {
                    menu_routes_ref
                        .iter()
                        .find(|m| m.id.to_string() == route.pid)
                        .map(|m| m.name.clone())
                }
            },
            |route| route.meta.order,
            |route, children| {
                route.children = Some(children);
            },
        );

        let home = "home".to_string();

        Ok(UserRoute { routes, home })
    }
}

/// 生成认证输出（访问令牌与刷新令牌）
pub async fn generate_auth_output(
    user_id: String,
    username: String,
    role_codes: Vec<String>,
    domain_code: String,
    organization_name: Option<String>,
    audience: Audience,
) -> Result<AuthOutput, AuthError> {
    let claims = Claims::new(
        user_id,
        audience.as_str().to_string(),
        username,
        role_codes,
        domain_code,
        organization_name,
    );

    let token = JwtUtils::generate_token(&claims)
        .await
        .map_err(|e| AuthError::TokenGeneration(e.to_string()))?;

    Ok(AuthOutput {
        token,
        refresh_token: Ulid::new().to_string(),
    })
}

/// 认证事件监听器
#[instrument(skip(rx))]
pub async fn auth_login_listener(
    mut rx: tokio::sync::mpsc::UnboundedReceiver<Box<dyn Any + Send>>,
) {
    while let Some(event) = rx.recv().await {
        if let Some(auth_event) = event.downcast_ref::<AuthEvent>()
            && let Err(e) = handle_auth_event(auth_event).await
        {
            project_error!("Failed to handle AuthEvent: {:?}", e);
        }
    }
}

/// 处理认证事件
#[instrument(skip(auth_event), fields(user_id = %auth_event.user_id, username = %auth_event.username))]
async fn handle_auth_event(auth_event: &AuthEvent) -> Result<(), EventError> {
    AuthEventHandler::handle_login(auth_event.clone())
        .await
        .map_err(|e| EventError::LoginHandlerError(format!("{:?}", e)))
}

/// JWT 创建事件监听器
#[instrument(skip(rx))]
pub async fn jwt_created_listener(mut rx: tokio::sync::mpsc::UnboundedReceiver<String>) {
    while let Some(jwt) = rx.recv().await {
        project_info!("JWT created: {}", jwt);
        // TODO: Consider storing the token into the database
    }
}

#[cfg(test)]
mod tests {
    use chrono::Utc;
    use mockall::predicate::eq;
    use server_model::entities::{sea_orm_active_enums::Status, sys_user::Model as SysUserModel};

    use super::*;
    use crate::admin::sys_auth_service::ports::{MockLoginAttemptPort, MockSysAuthRepositoryPort};

    /// 构造系统账号模型（密码落库为 Argon2 哈希）
    fn sys_user(status: Status, password: &str) -> SysUserModel {
        SysUserModel {
            id: 1,
            username: "alice".to_string(),
            password: SecureUtil::hash_password(password.as_bytes()).unwrap(),
            domain: "built-in".to_string(),
            built_in: false,
            avatar: None,
            email: None,
            phone_number: None,
            nick_name: "艾丽丝".to_string(),
            status,
            created_at: Utc::now().naive_utc(),
            created_by: "-1".to_string(),
            updated_at: None,
            updated_by: None,
        }
    }

    /// 构造只返回指定账号的仓库
    fn repo_with_user(user: SysUserModel) -> MockSysAuthRepositoryPort {
        let mut repo = MockSysAuthRepositoryPort::new();
        repo.expect_find_user()
            .with(eq("alice"))
            .times(1)
            .returning(move |_| Ok(Some((user.clone(), "内置域".to_string()))));
        repo
    }

    /// 构造不参与登录锁定逻辑的服务实例
    fn service_with_repo(repo: MockSysAuthRepositoryPort) -> SysAuthService {
        SysAuthService::new(Box::new(repo), Box::new(MockLoginAttemptPort::new()))
    }

    #[tokio::test]
    async fn enabled_account_can_login() {
        let mut repo = repo_with_user(sys_user(Status::Enabled, "secret123"));
        repo.expect_find_role_codes_by_user_id()
            .with(eq(1))
            .times(1)
            .returning(|_| Ok(vec!["ROLE_SUPER".to_string()]));

        let service = service_with_repo(repo);
        let (user, roles) = service
            .verify_user("alice", "secret123", "built-in")
            .await
            .unwrap();

        assert_eq!(user.domain_code, "built-in");
        assert_eq!(roles, vec!["ROLE_SUPER".to_string()]);
    }

    #[tokio::test]
    async fn disabled_account_is_rejected_even_with_correct_password() {
        let service = service_with_repo(repo_with_user(sys_user(Status::Disabled, "secret123")));

        let result = service.verify_user("alice", "secret123", "built-in").await;

        assert!(matches!(result, Err(AuthError::UserDisabled)));
    }

    #[tokio::test]
    async fn banned_account_is_rejected() {
        let service = service_with_repo(repo_with_user(sys_user(Status::Banned, "secret123")));

        let result = service.verify_user("alice", "secret123", "built-in").await;

        assert!(matches!(result, Err(AuthError::UserDisabled)));
    }

    /// 密码校验先于状态校验：停用账号 + 错误密码只返回凭证类错误，
    /// 未认证请求无法借状态提示探测账号
    #[tokio::test]
    async fn wrong_password_is_reported_before_account_status() {
        let service = service_with_repo(repo_with_user(sys_user(Status::Disabled, "secret123")));

        let result = service
            .verify_user("alice", "wrong-password", "built-in")
            .await;

        assert!(matches!(result, Err(AuthError::WrongPassword)));
    }

    #[tokio::test]
    async fn locked_ip_and_account_is_rejected() {
        let mut login_attempt = MockLoginAttemptPort::new();
        login_attempt
            .expect_lock_remaining_secs()
            .with(eq("127.0.0.1"), eq("alice"))
            .times(1)
            .returning(|_, _| Some(900));

        let service = SysAuthService::new(
            Box::new(MockSysAuthRepositoryPort::new()),
            Box::new(login_attempt),
        );

        let result = service.check_login_security("alice", "127.0.0.1").await;

        assert!(matches!(
            result,
            Err(AuthError::TooManyAttempts {
                retry_after_seconds: 900
            })
        ));
    }

    #[tokio::test]
    async fn fifth_failure_locks_the_ip_account_pair() {
        let mut login_attempt = MockLoginAttemptPort::new();
        login_attempt
            .expect_record_failure()
            .with(eq("127.0.0.1"), eq("alice"))
            .times(1)
            .returning(|_, _| Some(900));

        let service = SysAuthService::new(
            Box::new(MockSysAuthRepositoryPort::new()),
            Box::new(login_attempt),
        );

        let error = service
            .record_login_failure("alice", "127.0.0.1", AuthError::WrongPassword)
            .await;

        assert!(matches!(
            error,
            AuthError::TooManyAttempts {
                retry_after_seconds: 900
            }
        ));
    }

    #[tokio::test]
    async fn account_status_errors_do_not_count_as_login_failures() {
        let mut login_attempt = MockLoginAttemptPort::new();
        login_attempt.expect_record_failure().times(0);

        let service = SysAuthService::new(
            Box::new(MockSysAuthRepositoryPort::new()),
            Box::new(login_attempt),
        );

        let error = service
            .record_login_failure("alice", "127.0.0.1", AuthError::UserDisabled)
            .await;

        assert!(matches!(error, AuthError::UserDisabled));
    }

    #[tokio::test]
    async fn successful_login_clears_failure_counter() {
        let mut login_attempt = MockLoginAttemptPort::new();
        login_attempt
            .expect_clear()
            .with(eq("127.0.0.1"), eq("alice"))
            .times(1)
            .returning(|_, _| ());

        let service = SysAuthService::new(
            Box::new(MockSysAuthRepositoryPort::new()),
            Box::new(login_attempt),
        );

        service.clear_login_failures("alice", "127.0.0.1").await;
    }
}
