# sys_endpoint_service（系统端点服务）

API 端点的注册同步、分页查询与按控制器聚合的端点树。

- **形态**：完整服务。判定规则见 code-style.md「服务形态」。

## 提供什么

- [`TEndpointService`](service.rs)：服务契约（`Arc<dyn ...>` 注入，测试可 mock）——
  `sync_endpoints` / `find_paginated_endpoints` / `tree_endpoint`。
- [`SysEndpointRepositoryPort`](ports.rs)：端点行读写端口，由
  `adapters/sys_endpoint_repository_adapter.rs` 的 `SysEndpointRepositoryAdapter` 实现。
- 输入/输出 DTO 在 `input.rs` / `output.rs`；错误枚举 [`EndpointError`](errors.rs)。

## 关键不变量

- 同步是全量对齐语义：新增、更新，并清理代码里已移除的端点，
  端点表始终以当前路由注册为准。
