# system_log_service（系统日志服务）

读取服务器 systemd journal（`journalctl`）供后台排查问题。

- **形态**：完整服务。判定规则见 code-style.md「服务形态」。

## 提供什么

- [`TSystemLogService`](service.rs)：服务契约（`Arc<dyn ...>` 注入，测试可 mock），
  `list_system_logs`。
- [`JournalReaderPort`](ports.rs)：日志读取端口，由
  [`adapters/journalctl_adapter.rs`](adapters/journalctl_adapter.rs) 的
  `JournalctlAdapter` 实现（exec `journalctl`）。
- 输入/输出 DTO 在 `input.rs` / `output.rs`；错误枚举 [`SystemLogError`](errors.rs)。

## 关键不变量

- 只读服务：不提供任何写操作。
- 单元名必须命中配置白名单（`system_log.units`）；未配置或白名单为空
  一律视为功能未开启并拒绝查询；缺省单元取白名单第一项。
