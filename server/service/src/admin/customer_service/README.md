# customer_service（平台用户运营服务）

前台注册账号（`tb_user`）的后台运营视角：分页检索、查看详情、启用 / 禁用。
模板里这是**新业务模块的参考样板**——受众侧 `admin` 下的一个完整 port-adapter 服务。

- **形态**：完整服务。判定规则见 code-style.md「服务形态」。

## 提供什么

- [`TCustomerService`](service.rs)：服务契约（`Arc<dyn ...>` 注入，测试可 mock）——
  `list_users` / `get_user` / `update_status`。
- [`CustomerRepositoryPort`](ports.rs)：账号读写端口，由
  `adapters/customer_repository_adapter.rs` 的 `CustomerRepositoryAdapter` 实现（admin 连接）。
- [`CustomerPresencePort`](ports.rs)：「最近在线」判定端口，由
  `adapters/customer_presence_adapter.rs` 的 `RedisCustomerPresenceAdapter` 实现（批量 MGET
  APP 认证中间件写入的心跳键，键与 TTL 见 `server_core::web::presence`）。
- 输入/输出 DTO 在 `input.rs` / `output.rs`；错误枚举 [`CustomerError`](errors.rs)。

## 关键不变量

- `is_online` 只是展示用的活动信号（Redis 心跳键未过期 = 5 分钟内发过请求），不是登录态：
  端口读取失败时降级为全部离线，列表本身不受影响。
- 启用 / 禁用只改账号状态字段，不级联改动其他模块的数据——业务模块要联动时，
  在自己的服务里订阅 `events`，不要把写操作塞进本服务。
