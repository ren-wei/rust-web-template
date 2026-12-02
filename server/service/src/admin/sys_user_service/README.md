# sys_user_service（系统用户服务）

后台系统用户的分页查询、创建、详情、更新与删除。

- **形态**：完整服务。判定规则见 code-style.md「服务形态」。

## 提供什么

- [`TUserService`](service.rs)：服务契约（`Arc<dyn ...>` 注入，测试可 mock）——
  `find_paginated_users` / `find_all` / `create_user` / `get_user` /
  `update_user` / `delete_user`。
- [`SysUserRepositoryPort`](ports.rs)：用户行读写端口，由
  `adapters/sys_user_repository_adapter.rs` 的 `SysUserRepositoryAdapter` 实现。
- 输入/输出 DTO 在 `input.rs` / `output.rs`；错误枚举 [`UserError`](errors.rs)；
  单元测试在 `tests.rs`。

## 关键不变量

- 这里的用户是后台管理员（`sys_user`），与前台注册用户
  （`admin::customer_service`）是两套账号，互不混用。
