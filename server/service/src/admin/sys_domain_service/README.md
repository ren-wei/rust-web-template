# sys_domain_service（系统域服务）

系统域的分页查询与详情。系统已收敛为单域，写接口保留但一律拒绝。

- **形态**：完整服务。判定规则见 code-style.md「服务形态」。

## 提供什么

- [`TDomainService`](service.rs)：服务契约（`Arc<dyn ...>` 注入，测试可 mock）——
  `find_paginated_domains` / `get_domain` / `create_domain` / `update_domain` /
  `delete_domain`。
- [`SysDomainRepositoryPort`](ports.rs)：域行读写端口，由
  `adapters/sys_domain_repository_adapter.rs` 的 `SysDomainRepositoryAdapter` 实现。
- 输入/输出 DTO 在 `input.rs` / `output.rs`；错误枚举 [`DomainError`](errors.rs)；
  单元测试在 `tests.rs`。

## 关键不变量

- 单域收敛是产品决策：创建 / 修改 / 删除在契约层显式返回错误，
  读接口继续供登录日志等场景按域展示。
