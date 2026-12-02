# sys_operation_log_service（操作日志服务）

后台操作日志的事件落库、分页查询与 CSV 导出。

- **形态**：完整服务。判定规则见 code-style.md「服务形态」。

## 提供什么

- [`TOperationLogService`](service.rs)：服务契约（`Arc<dyn ...>` 注入，测试可 mock）——
  `handle_operation_log_event` / `find_paginated_operation_logs` /
  `export_operation_logs`。
- [`SysOperationLogRepositoryPort`](ports.rs)：日志行读写端口，由
  `adapters/sys_operation_log_repository_adapter.rs` 的
  `SysOperationLogRepositoryAdapter` 实现。
- 输入/输出 DTO 在 `input.rs` / `output.rs`；错误枚举 [`OperationLogError`](errors.rs)。

## 关键不变量

- 写入只有一个入口：中间件产出的 `OperationLogContext` 事件；查询与导出只读。
- CSV 拼装复用 `admin::helper::csv_helper`，与登录日志导出口径一致。
