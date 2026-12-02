# sys_auth_service（后台认证服务）

管理后台管理员的账号密码登录、令牌刷新与用户路由查询，
是 `/admin` 登录态的唯一入口。

- **形态**：完整服务。判定规则见 code-style.md「服务形态」。

## 提供什么

- [`TAuthService`](service.rs)：服务契约（`Arc<dyn ...>` 注入，测试可 mock）——
  `pwd_login` / `refresh_token` / `get_user_routes`。
- [`SysAuthRepositoryPort`](ports.rs)：管理员账号与令牌存储端口，由
  `adapters/sys_auth_repository_adapter.rs` 的 `SysAuthRepositoryAdapter` 实现。
- [`LoginContext`](context.rs)：一次登录的上下文（IP、端口、归属地、UA、
  请求 ID、登录方式）。
- 输入/输出 DTO 在 `input.rs` / `output.rs`；错误枚举 [`AuthError`](errors.rs)。

## 关键不变量

- 登录成功与失败都经 `admin::event_handlers::AuthEventHandler` 落登录日志，
  审计不阻断登录主流程。
- `get_user_routes` 按角色聚合菜单/路由，是后台前端唯一的权限路由来源。
