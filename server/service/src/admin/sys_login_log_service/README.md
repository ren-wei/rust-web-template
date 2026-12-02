# sys_login_log_service（登录日志服务）

后台登录日志的分页查询与 CSV 导出。

- **形态**：完整服务。判定规则见 code-style.md「服务形态」。

## 提供什么

- [`TLoginLogService`](service.rs)：服务契约（`Arc<dyn ...>` 注入，测试可 mock），
  `find_paginated_login_logs` / `export_login_logs`。
- [`SysLoginLogRepositoryPort`](ports.rs)：日志行读取端口，由
  `adapters/sys_login_log_repository_adapter.rs` 的 `SysLoginLogRepositoryAdapter` 实现。
- 输入/输出 DTO 在 `input.rs` / `output.rs`；错误枚举 [`LoginLogError`](errors.rs)。

## 关键不变量

- 只读服务：日志写入在登录链路（`admin::event_handlers`），这里不提供任何写入口。
- CSV 拼装复用 `admin::helper::csv_helper`，转义口径与后台其他导出一致。
