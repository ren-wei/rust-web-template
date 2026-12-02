# sys_role_service（系统角色服务）

系统角色的分页查询、创建、详情、更新与删除。

- **形态**：完整服务。判定规则见 code-style.md「服务形态」。

## 提供什么

- [`TRoleService`](service.rs)：服务契约（`Arc<dyn ...>` 注入，测试可 mock）——
  `find_paginated_roles` / `create_role` / `get_role` / `update_role` / `delete_role`。
- [`SysRoleRepositoryPort`](ports.rs)：角色行读写端口，由
  `adapters/sys_role_repository_adapter.rs` 的 `SysRoleRepositoryAdapter` 实现。
- 输入/输出 DTO 在 `input.rs` / `output.rs`；错误枚举 [`RoleError`](errors.rs)；
  单元测试在 `tests.rs`。

## 关键不变量

- 只管角色本体：角色到权限/路由/用户的分配在 `admin::sys_authorization_service`。
