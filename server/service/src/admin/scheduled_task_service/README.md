# scheduled_task_service（定时任务执行记录服务）

定时任务的执行留痕：记录每次执行结果，供后台查询近期运行情况。

- **形态**：完整服务（轻量：单表读写）。判定规则见 code-style.md「服务形态」。

## 提供什么

- [`TScheduledTaskRecordService`](service.rs)：服务契约（`Arc<dyn ...>` 注入，测试可 mock），
  `record_execution` / `list_records`。
- [`ScheduledTaskRepositoryPort`](ports.rs)：执行记录端口，实现直接写在
  [`adapters.rs`](adapters.rs) 的 `ScheduledTaskRepositoryAdapter`（trait 实现与 SQL 同文件）。
- 输入/输出 DTO 在 `input.rs` / `output.rs`；错误枚举 [`ScheduledTaskError`](errors.rs)。

## 关键不变量

- 只记录与查询，不调度：任务触发时机由 worker/调度侧决定，这里只是留痕窗口。
