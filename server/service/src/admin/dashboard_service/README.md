# dashboard_service（概览看板服务）

管理后台首页看板：累计/今日统计与实时指标的聚合查询。

- **形态**：完整服务。判定规则见 code-style.md「服务形态」。

## 提供什么

- [`TDashboardService`](service.rs)：服务契约（`Arc<dyn ...>` 注入，测试可 mock），
  `get_stats` / `get_realtime`。
- 端口（[ports.rs](ports.rs)）：`DashboardRepositoryPort`（统计 SQL）、
  `DashboardCachePort`（结果缓存）。
- 端口实现在 [`adapters.rs`](adapters.rs)：`DashboardRepositoryAdapter`、
  `RedisDashboardCacheAdapter`。
- 输入/输出 DTO 在 `input.rs` / `output.rs`；错误枚举 [`DashboardError`](errors.rs)。

## 关键不变量

- 看板结果走 Redis 缓存（TTL 60 秒），刷新频率再高也不放大到数据库。
