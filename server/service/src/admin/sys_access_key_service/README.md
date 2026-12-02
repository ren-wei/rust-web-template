# sys_access_key_service（AccessKey 管理服务）

后台 AccessKey 的分页查询、创建、删除与初始化注册。

- **形态**：完整服务。判定规则见 code-style.md「服务形态」。

## 提供什么

- [`TAccessKeyService`](service.rs)：服务契约（`Arc<dyn ...>` 注入，测试可 mock）——
  `find_paginated_access_keys` / `create_access_key` / `delete_access_key` /
  `initialize_access_key`。
- [`SysAccessKeyRepositoryPort`](ports.rs)：AccessKey 行读写端口，由
  `adapters/sys_access_key_repository_adapter.rs` 的 `SysAccessKeyRepositoryAdapter` 实现。
- 输入/输出 DTO 在 `input.rs` / `output.rs`；错误枚举 [`AccessKeyError`](errors.rs)；
  单元测试在 `tests.rs`。
