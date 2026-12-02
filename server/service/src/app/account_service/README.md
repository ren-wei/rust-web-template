# account_service（账号注销服务）

前台侧账号注销的完整生命周期：查询注销状态、发起注销申请（进入冷静期）、
撤销申请，以及冷静期到期后的批量清理执行。

- **形态**：完整服务。判定规则见 code-style.md「服务形态」。

## 提供什么

- [`TAppAccountDeletionService`](service.rs)：服务契约（`Arc<dyn ...>` 注入，测试可 mock）。
  `status` / `request` / `cancel` 面向用户操作，`process_due` 由调度触发、处理到期账号。
- 端口（[ports.rs](ports.rs)）：`AccountDeletionRepositoryPort`（账号读写与匿名化）、
  `AccountPasswordPort`（校验注销密码）、`AccountTokenPort`（凭证失效）。
- 端口实现在 [`adapters.rs`](adapters.rs)。
- 输入/输出 DTO 在 `input.rs` / `output.rs`；错误枚举 [`AppAccountError`](errors.rs)。

## 关键不变量

- 注销是两阶段：`request` 只落申请与冷静期，真正的资源清理只发生在 `process_due`；
  冷静期内 `cancel` 可完整撤销。
- 清理先失效凭证（`AccountTokenPort`），再对账号做匿名化收尾（用户名 / 邮箱 / 手机号置空占位），
  保留 `id` 供历史数据关联。
- 新增业务模块时，把该模块的用户数据清理挂进 `AccountDeletionRepositoryPort` 的实现里，
  不要绕过本服务另起一条注销链路。
