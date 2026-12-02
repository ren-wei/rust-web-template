# server/it —— 集成测试脚手架

面向**所有流程需求**的集成测试基座：前台认证与账号、后台系统管理、在线状态、库结构契约……
每个流程一个文件放进 `tests/`，共用这里的装配、DB、HTTP 与 Token 能力。
参考测试文档里的步骤（如 `docs/src/testing/*`、`docs/src/development/*`）逐条落成用例。

## 快速开始

```bash
make deps-up      # PostgreSQL + Redis（首次或数据卷被删后需要）
make test         # 全部测试（含集成测试）
make test-unit    # 只跑单元测试（不依赖 PostgreSQL/Redis）
make test-it      # 跑集成测试
make test-it-v    # 同上，串行执行并打印用例输出（排查用）
```

没有依赖容器时集成测试会**直接失败**，不会静默跳过，先执行 `make deps-up`。`make test`
会跑整个 workspace（含 `server-it`），因此同样需要 PostgreSQL/Redis；只跑单元测试用
`make test-unit`。

## 目录约定

```
src/harness/          # 基座：装配、DB、HTTP、Token（流程无关）
├── mod.rs            # harness()：初始化 + 请求投递
├── db.rs             # 测试库准备（模板克隆）、SQL 辅助
├── oss.rs            # 内存对象存储替身（FakeOss）：造数据 + 调用记录
├── http.rs           # 请求构造 + 响应断言（Res<T>）
└── fixtures.rs       # 流程用例共用的前置数据与查询：造用户、签发 Token、常用断言助手
tests/
├── smoke.rs          # 装配链冒烟（health / 鉴权 / casbin）
├── schema_contract.rs# 库结构与 roles.sql 的一致性契约
├── auth_flow.rs      # 流程样板：后台登录 → 用登录态访问（登录日志、防撞库、退出）
├── account_flow.rs   # 流程：App 账号（登录只认邮箱/手机号、显示名可重复且可编辑）
├── customer_presence_flow.rs # 流程：在线状态（带 Token 请求写心跳 → 后台用户列表读「最近在线」）
└── schema_contract.rs# 契约：库结构与 roles.sql / 迁移列表一致（默认库与 IT_MODE=shared 通用）
```

新增流程：`tests/<domain>_flow.rs`，结构照 `auth_flow.rs`——自上而下按流程步骤走，
断言既看 HTTP（业务码、关键字段），也看落库结果（`it.query_i64` / `it.query_values` / `it.exec`）。

同一文件里的测试**共用一套库**且默认并行执行，用例之间要用不同的数据（不同邮箱、不同用户），
或者干脆自己清理；需要跨用例串行时用 `#[tokio::test]` 之外的单测组织方式，或拆文件。
特别注意**全局副作用**：改 `tb_system_config` 的配置接口、按全表扫描的清理任务都会影响别的用例，
同一个文件里凡是用到它们的用例都要用一把文件级 `Mutex` 串行，否则会互相覆盖配置。

## 环境变量

| 变量 | 默认 | 说明 |
|------|------|------|
| `IT_MODE` | 克隆独立库 | `shared` = 直接用配置文件里的库（用于审计现有环境，如排查 dev 库漂移） |
| `IT_CONFIG_FILE` | `server/resources/application-dev.yaml` | 基础配置（DB/Redis/S3/JWT 都从这里读）；部署环境的两份配置端口/依赖栈都不同，别指向它们 |
| `IT_SUPERUSER_URL` | 配置里的 root 连接串 | 建模板/克隆/执行 `roles.sql` 用的超级用户连接串 |
| `IT_TEMPLATE_DB` | `it_template` | 克隆模板库名 |
| `IT_DB_PREFIX` | `it` | 独立测试库名前缀（实际名 `<prefix>_<pid>`） |
| `IT_KEEP_DB` | 关 | `1` = 保留本次测试库，且跳过启动时的残留库清理（排查用） |
| `IT_REBUILD_TEMPLATE` | 关 | `1` = 删掉模板库重建（改了 `roles.sql` 或要强制干净时用） |
| `RUST_LOG` | 关 | 设上才装日志订阅器（服务初始化日志量很大） |

## 设计要点

- **进程内起服务**：`initialize_router()` 装配出与线上同一条中间件链的真实 Router，
  用 `tower::ServiceExt::oneshot` 投递请求，不 bind 端口、不需要 docker 端口映射。
- **自带 runtime**：`#[tokio::test]` 每个用例各建一个 runtime，用例结束即销毁；而脚手架是
  进程级状态（连接池、事件监听器）。连接池若建在某个用例的 runtime 上，该用例一结束连接就
  失效，后续用例会卡在 `Connection pool timed out`。所以初始化与所有请求/SQL 交互都跑在
  脚手架自己的 runtime 上（用例只负责 await）。
- **真实数据库、隔离运行**：每个测试二进制从模板库 `CREATE DATABASE ... TEMPLATE` 克隆一套
  自己的库（`it_<pid>`），跑完互不污染；库整体丢弃比逐表清理更可靠。
- **模板库自举**：建库 → 跑全量迁移 → 应用 `migration/src/roles.sql`。角色/RLS 授权只有
  `roles.sql` 一个来源，测试库与它保持一致，否则 admin 连接会被 RLS 静默过滤成空结果
  （见 `server/service/tests/rls_guard.rs` 的说明）。建模板与克隆被一把 PostgreSQL 咨询锁
  串行化，多个测试二进制可以并行启动。
- **前置条件**：`roles.sql` 以超级用户执行，且要求**角色 `root` 是超级用户**（依赖容器由
  compose.yaml 的 `POSTGRES_USER=root` 初始化）。集群超级用户另有其人时用 `IT_SUPERUSER_URL`
  指定；`root` 不是超级用户时脚本会自行中止，脚手架会直接失败并打印原因。
- **Token**：`test_token(audience, sub, role, domain)` 按线上同一套密钥签发；
  `admin_token()` 对应内置管理员（`sys_user.id=2` / `ROLE_ADMIN` / `built-in`）。
- **连接池收得很小**：四个角色各 1~4 条（集成测试不需要大池子，避免把共享集群占满）。
- **请求补齐线上环境**：自动注入 `ConnectInfo<SocketAddr>`（`oneshot` 没有 serve 那一层）
  和默认 `User-Agent`，否则登录这类 handler 会取不到客户端信息。
- **对象存储是内存替身**：`harness::oss::FakeOss` 是 `OssServicePort` 的内存实现，
  新增带 OSS 依赖的业务后在装配点替换真实适配器——签名、读写与清理流程不碰网络，也不需要真实桶。
  测试自己扮演客户端直传（`it.oss().stage_part(...)` / `put_object(...)`），
  再断言服务端的调用序列（`it.oss().calls()`）与最终对象（`has_object` / `object_size`）。
  新增业务时用 `FakeOss::fail(op, msg)` 注入对象存储报错，验证降级分支。
- **断言看业务码**：本项目业务错误多为 HTTP 200 + 非 200 业务码，统一用
  `resp.assert_code(1503)` / `resp.assert_ok()`，失败信息里带截断后的响应体。

## 两种模式

| 模式 | 用途 | 说明 |
|------|------|------|
| 默认（克隆库） | 跑流程用例 | 每个测试二进制一套干净库，可与共享环境并行 |
| `IT_MODE=shared` | 审计现有环境 | 直接跑配置里的库：`schema_contract.rs` 会照 `roles.sql` 检查授权/RLS 漂移，`auth_flow.rs` 等流程用例则直接在真实数据上跑，**可能因为环境漂移而失败**——这正是它的用途 |

`make test-it IT_MODE=shared` 就能查 dev 库是否落后于 `roles.sql`（例如新表没补授权、
没开 RLS），比人工比对靠谱。

## 已知限制 / 下一步

- **OSS 替身不覆盖真实 S3 语义**：`FakeOss` 只保证业务代码依赖到的那几条（对象不存在报错、
  `move_object` 撞车返回 `ObjectAlreadyExists`、删除幂等、分片上游不存在会报错），
  不做校验和、不模拟超时/限流；要覆盖这些得用 `FakeOss::fail(op, msg)` 做定向失败注入。
  真实适配器（`OssServiceAdapter`）的行为仍由 `server-shared` 的单测覆盖。
- **暂未使用的替身能力**：`FakeOss::fail` / `recover`（对象存储报错的降级分支）已经就位，
  模板自带的用例还没用到，接业务后按需补。
- **时间不可控**：过期/回收类用例依赖给清理入口传 `now`（或注入 `ClockPort`），
  不要写成 `tokio::time::sleep` 真等。
- **Redis 未隔离**：所有运行共用配置里的那个 Redis db，验证码、nonce 之类会互相影响；
  需要时按库名切换 db，或给键加前缀。
- **测试库清理**：进程正常退出时自动 `DROP DATABASE ... WITH (FORCE)`；异常退出留下的
  `it_<pid>` 会在下一次测试启动时自动回收。回收前用 `rt_it:db:<database>` 咨询锁判断，
  不会误删仍在运行的测试库。需要保留现场时设置 `IT_KEEP_DB=1`。
