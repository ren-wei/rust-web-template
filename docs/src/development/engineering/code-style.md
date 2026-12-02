# 后端代码风格

## 服务结构

每个业务服务位于 `server/service/src/{app,admin,shared}/{name}_service/`：

| 文件 | 职责 |
|---|---|
| `mod.rs` | 模块导出与默认装配工厂（`create_default_*` / `create_*_port` 统一定义在这里） |
| `service.rs` | 服务 trait `T{Name}` 与实现 |
| `ports.rs` | 端口 trait 与端口 DTO |
| `input.rs` / `output.rs` | 服务输入/输出 DTO 与纯转换 |
| `adapters/` | 只放端口实现：一个 adapter 一个文件，文件名以 `_adapter.rs` 结尾 |
| `sql.rs` / `sql/` | 函数形态共享 SQL 原语（无端口抽象、无状态；只经 `mod.rs` 导出） |
| `errors.rs` | 唯一错误枚举 `{Service}Error` |
| `README.md` | 模块边界、端口职责与关键不变量 |
| `tests.rs` | 单元测试，可内嵌在 `service.rs` |

`admin` 与 `app` 是平级受众，不能互相导入。跨受众能力放
`service/src/shared/{name}_service/`，受众只依赖它的 service / port；通用工具放
`service/src/helper`。受众私有的 SQL 留在各自服务的 `adapters/`。
模板默认没有 `shared/` 目录：出现第一个跨受众能力时再新建，并在 `server/service/src/lib.rs` 挂载。

## 端口与适配器

- 端口 trait 只能写在 `ports.rs`，命名 `{Feature}Port`；继承 `Send + Sync`，异步方法使用 `#[async_trait]`。
- 适配器命名 `{Impl}{Feature}Adapter`，实现对应端口，提供 `new()` 与 `Default`。
- 端口方法返回本服务的 `{Service}Error`，不另建仓储错误枚举。
- 同一聚合、同一事务边界、总是一起调用的操作放在一个端口；不要为对称制造碎片端口。
- 需要 mock 的端口使用 `#[cfg_attr(test, mockall::automock)]`。
- `adapters/` 目录只放端口实现：文件名以 `_adapter.rs` 结尾、文件内含 `pub struct` 与 trait
  实现。无状态、无需多态接缝的代码不得借住 `adapters/`，一律改用函数形态（见「服务形态」）。
  由 `server/service/tests/service_shape_guard.rs` 强制执行。

## 服务实现

- 服务 trait 与实现都写在 `service.rs`；结构体持有 `Arc<dyn Port>`，使用 `#[derive(Clone)]`。
- 业务方法接收 `Input` DTO，参数命名为 `input`；方法名使用 `<动词>_<对象>`。
- 关键方法使用 `#[instrument]`；涉及用户、任务等业务对象时在 span 中带 ID。
- 事务、并发控制、幂等判断放在服务或适配器的事务边界内，不散落在 API 层。
- 共享能力（OSS、验证码、缓存等）由 `server/initialize/src/router_initialization.rs` 在各路由装配点现场装配（使用时装配），再注入各服务；除调度器与访问密钥中间件的进程内注册表外不做全局单例，也没有集中装配文件。
- 不再维护全局组合根或根级 `repository/`；共享服务与普通服务使用同一套目录结构。

## 命名

| 对象 | 规则 | 示例 |
|---|---|---|
| 端口 | `{功能}Port` | `TokenStoragePort` |
| 适配器 | `{实现}{功能}Adapter` | `RedisTokenStorageAdapter` |
| 服务 trait | `T{Name}` | `TAppAuthService` |
| 错误 | `{Service}Error` | `AppAuthError` |
| 输入/输出 | `XxxInput` / `XxxOutput` | `CreateLinkInput` |
| HTTP 请求 | `XxxRequest` / `XxxQuery` | `CreateLinkRequest` |

领域已有枚举时直接使用枚举，不用字符串；字符串到枚举的转换放在 API 或适配器边界。

## 错误与日志

- 每个服务只有一个错误枚举，使用 `thiserror`；外部错误通过 `From` 汇聚。
- 实现 `ApiError` 提供业务码与消息；需要 HTTP 响应时转换为 `AppError`。
- 所有最终返回错误的位置先写 `project_error!`，日志包含业务 ID、操作与关键输入；`From` 只做转换，不重复打印。
- 日志正文使用英文；中文只用于注释、文档和用户可见文案。
- 不吞异常；捕获后要么恢复状态并重新抛出，要么转换为明确的业务错误。

## DTO 与转换

- Service 层输入输出统一 `XxxInput` / `XxxOutput`；HTTP 层使用 `XxxRequest` / `XxxResponse`。
- 纯字段映射实现 `From` 并放在 `output.rs`；涉及数据库、OSS、网络或异步调用的转换留在 service 或 adapter。
- 可枚举字段必须使用枚举；禁止在 service 内维护分散的字符串 `match`。
- 列表、筛选、查询也是输入，不用 `XxxQuery` 命名 service DTO。

## 数据库

- 能用 SeaORM 实体查询表达的读写优先用实体查询；原生 SQL 必须参数化。
- PostgreSQL 枚举列在原生 SQL 中显式转文本，例如 `status::text AS status`。
- `UPDATE ... RETURNING *` 不要直接解码为实体；先看 `rows_affected`，再按主键查询。
- 受 RLS 保护的表必须使用 `db_helper::exec_with_current_config`，并选择正确的角色与身份。
- 配额扣减、租约抢占、状态流转使用带条件的原子 SQL；需要跨表一致时放在同一事务。
- 审计字段与业务字段分离；历史记录保留操作时的快照，精确定位始终使用 ID。

## 依赖注入

- 服务默认自己持有适配器；只有被多个受众共享的能力才下沉到 `shared/*_service`。
- OSS、验证码等共享能力由启动装配创建并注入，服务不自行 new 全局客户端。
- 受众的端口实现可以是一个简单适配器，也可以是另一个服务；依赖必须单向，禁止环。
- `create_default_xxx_service()` 只做装配，不写业务逻辑；工厂（`create_default_*` / `create_*_port`）
  统一定义在 `mod.rs`，任何 `service.rs` 不得定义（守卫强制）。
- 测试中用 mock 端口替换外部依赖；守卫测试可以扫描模块依赖，防止 `admin` / `app` 越界。

### 服务形态（`shared/*_service`）

服务形态由文件签名判定、不看实现即可确认；每个共享服务的 `README.md` 必须以
「形态：」行声明自身形态，`server/service/tests/service_shape_guard.rs` 强制执行。

1. **完整服务**：`service.rs` 的 `T{Name}Service` trait + 本地结构体实现（持有
   `Arc<dyn Port>`），端口在 `ports.rs`、实现在 `adapters/`。业务决策与多端口组合
   写在这一层；受众依赖 `Arc<dyn T{Name}Service>`（可 mock）。
2. **纯端口服务**：能力就是一组表的原子 SQL，受众直接依赖按聚合拆分的
   `Arc<dyn XxxPort>`；不再包一层门面 trait——
   门面只会破坏按聚合的 mock 粒度。
3. **外部实现契约**（受控特例，新增需评审）：契约定义在 shared、实现写在拥有底层
   运行态的受众并由启动装配注入。硬签名：本模块无默认工厂、目录内无实现；
   README 必须写明「外部实现契约」。模板默认没有这种形态的服务，仅当「实现所需状态
   归受众所有、实现在 shared 会形成反向依赖」时才允许，否则回归前两种形态。
4. **函数形态原语**：无状态、无需多态接缝的共享 SQL——连接现取，或参数是调用方
   传入的 `&impl ConnectionTrait`（泛型连接参数不是对象安全的，本就无法 trait 化）
   ——放 `sql.rs`（单文件）或 `sql/`（多文件），由 `mod.rs` 统一导出，受众不 `use`
   服务内部路径；纯函数形态服务不需要 `service.rs`。

判定顺序：要组合多个端口或写业务决策 → 完整服务；需要被注入或 mock → 端口 +
适配器；都不需要 → 函数形态。

## 测试

- 单元测试放在服务目录，覆盖正常流程、边界、错误映射与幂等。
- 集成测试放 `server/it`，使用真实数据库与假 OSS 等外部服务。
- 测试名描述行为，一个测试只验证一个行为；断言结果，不绑定实现细节。
- 修改计费、配额、状态机、RLS 或迁移时，必须补对应测试。

## API 层

- handler 只做解析、鉴权上下文提取、调用 service、转换响应；不写业务分支。
- 请求类型实现 `Validate`；字段语义可枚举时使用枚举。
- 响应类型实现 `Serialize` 与 `ToSchema`；接口注解使用 `#[utoipa::path]`。
- 路由在 `server/router` 按受众注册；公开路由与受保护路由分开声明。
- 后台写操作必须记录操作日志；登录成功/失败记录登录日志。

## 文档与清理

- 新增服务必须提供 `README.md`，说明边界、端口、关键不变量与错误映射。
- 代码注释解释“为什么”，不复述代码；公共 API 使用文档注释。
- 删除功能时同时删除路由、服务、端口、迁移、配置、前端入口与文档引用，不留半套实现。
