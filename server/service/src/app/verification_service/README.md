# verification_service（验证码服务）

短信 / 邮件验证码的发送与校验，供注册、登录、找回密码与注销等流程复用。

- **形态**：完整服务。判定规则见 code-style.md「服务形态」。

## 提供什么

- [`TAppVerificationService`](service.rs)：服务契约（`Arc<dyn ...>` 注入，测试可 mock），
  `send_verification_code` / `verify_code`。
- 端口（[ports.rs](ports.rs)）：`CodeStoragePort`（Redis 存取与过期）、
  `NotificationServicePort`（经 `notification` 服务发短信 / 邮件）。
- 端口实现在 [`adapters.rs`](adapters.rs)。
- 错误枚举 [`AppVerificationError`](errors.rs)。
- 三个装配入口（[`mod.rs`](mod.rs)）：`create_default_verification_service`、
  `create_default_verification_service_with_notification`（注入通知服务）、
  `create_verification_service_with_config`（显式配置，测试用）。

## 关键不变量

- 发送频控落在存储端口（Redis `rate_limit` 键，TTL = `rate_limit_seconds`），
  进程重启不重置；验证码本体同样带 TTL（`expire_seconds`）。
- 验证码一经校验即删除（无论对错），天然防重放与暴力尝试；
  debug 构建下 `123456` 为万能验证码，仅用于本机开发与集成测试。
