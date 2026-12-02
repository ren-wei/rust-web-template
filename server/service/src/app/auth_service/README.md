# auth_service（前台用户认证服务）

前台站的注册、登录、令牌刷新与登出、密码找回 / 修改、资料维护与验证码发送，
是 `/app` 登录态的唯一入口。

- **形态**：完整服务。判定规则见 code-style.md「服务形态」。

## 提供什么

- [`TAppAuthService`](service.rs)：服务契约（`Arc<dyn ...>` 注入，测试可 mock）。
  `register` / `login` / `refresh_token` / `logout` / `reset_password` /
  `change_password` / `update_profile` / `get_user_info` / `send_verification_code`。
- 端口（[ports.rs](ports.rs)）：`TokenStoragePort`（Redis 令牌与刷新链）、
  `PasswordServicePort`（散列与校验）、`JwtServicePort`（签发与验签）、
  `UserRepositoryPort`（用户行读写）。
- 适配器（`adapters/`，声明在 [`adapters.rs`](adapters.rs)）：config、jwt_service、
  password_service、token_storage、user_repository，一实现一文件。
- 输入/输出 DTO 在 `input.rs` / `output.rs`；错误枚举 [`AppAuthError`](errors.rs)。

## 关键不变量

- 令牌刷新是轮换式：校验通过后旧刷新令牌立即删除，再签发新的访问 / 刷新令牌对。
- 注册后的业务副作用（建默认配置、初始化业务数据等）不写在本服务：需要时在
  `shared/*_service` 定义一个注册回调端口，由 `server/initialize` 的装配点注入实现，
  避免认证服务反向依赖业务表。模板默认没有这种回调。
