# system_config_service（系统配置服务）

「系统配置」页读写的配置项管理：列出可维护项（含默认值）与按键保存。

- **形态**：完整服务。判定规则见 code-style.md「服务形态」。

## 提供什么

- [`TSystemConfigService`](service.rs)：服务契约（`Arc<dyn ...>` 注入，测试可 mock），
  `list` / `update`。
- [`SystemConfigRepositoryPort`](ports.rs)：配置行读写端口，实现直接写在
  [`adapters.rs`](adapters.rs) 的 `AdminSystemConfigRepositoryAdapter`
  （trait 实现与 SQL 同文件）。
- 输入/输出 DTO 在 `input.rs` / `output.rs`；错误枚举 [`SystemConfigError`](errors.rs)；
  单元测试在 `tests.rs`。

## 关键不变量

- 可维护项是显式白名单（`service.rs` 的 `CONFIG_SPECS`）：模板默认不带业务配置项，
  每项带类型与默认值供前端渲染与兜底；不在名单内的键不可写。
- 新增一项只需要往 `CONFIG_SPECS` 里加一条：后台页面按返回值渲染，无需改前端。
- `update` 返回保存后的完整列表：读写的口径始终是同一份。
