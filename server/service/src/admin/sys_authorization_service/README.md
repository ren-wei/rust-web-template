# sys_authorization_service（系统授权服务）

角色维度的三类分配：权限（端点）、路由（菜单）与成员（用户）。

- **形态**：完整服务。判定规则见 code-style.md「服务形态」。

## 提供什么

- [`TAuthorizationService`](service.rs)：服务契约（`Arc<dyn ...>` 注入，测试可 mock）——
  `assign_permission` / `assign_routes` / `assign_users`。
- [`SysAuthorizationRepositoryPort`](ports.rs)：角色关联表读写端口，由
  `adapters/sys_authorization_repository_adapter.rs` 的
  `SysAuthorizationRepositoryAdapter` 实现。
- 输入 DTO 在 `input.rs`；错误枚举 [`AuthorizationError`](errors.rs)。

## 关键不变量

- 只做「分配」这一件事：角色本身的增删改在 `admin::sys_role_service`，
  菜单/端点的定义在各自的注册服务。
