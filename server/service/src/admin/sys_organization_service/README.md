# sys_organization_service（系统组织服务）

系统组织的分页查询（只读）。

- **形态**：完整服务（只读：仅查询端口）。判定规则见 code-style.md「服务形态」。

## 提供什么

- [`TOrganizationService`](service.rs)：服务契约（`Arc<dyn ...>` 注入，测试可 mock），
  `find_paginated_organizations`。
- [`SysOrganizationRepositoryPort`](ports.rs)：组织行读取端口，由
  `adapters/sys_organization_repository_adapter.rs` 的
  `SysOrganizationRepositoryAdapter` 实现。
- 输入/输出 DTO 在 `input.rs` / `output.rs`；错误枚举 [`OrganizationError`](errors.rs)。
