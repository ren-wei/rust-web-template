# 系统架构

## 架构全景

```mermaid
flowchart LR
    subgraph Clients["客户端"]
        Web["用户站"]
        Admin["管理后台"]
    end

    Nginx["Nginx / TLS"]

    subgraph Server["rust-web-template-server 进程"]
        API["HTTP API"]
        Services["业务 service 层<br/>每个 service 独立"]
        Scheduler["Scheduler"]
        Compose["启动装配<br/>RouterServices"]
    end

    subgraph Data["数据与存储"]
        PgBouncer["PgBouncer"]
        PG[("PostgreSQL")]
        Redis[("Redis")]
        OSS[("私有 OSS")]
        CDN["CDN"]
    end

    Web --> Nginx
    Admin --> Nginx
    Nginx --> API

    API --> Services
    Scheduler --> Services
    Compose -.->|"注入端口 / 适配器"| Services

    Services --> PgBouncer
    PgBouncer --> PG
    Services --> Redis

    Services -.->|"签发分片 / 下载 URL"| OSS
    Web -->|"分片直传"| OSS
    Web -->|"鉴权下载"| CDN
    CDN -->|"回源"| OSS
```

文件字节不经过 API 进程：客户端拿到签名 URL 后直连 OSS 或 CDN；服务端由 service 层处理鉴权、元数据与签名。
API 与 Scheduler 都只调用 service，再由 service 访问数据库；后端以单个 service 为最小单元，服务清单见下文。

## 后端架构

```mermaid
flowchart LR
    subgraph App["app 服务（用户站）"]
        Auth["auth_service"]
        Account["account_service"]
        Verification["verification_service"]
    end

    subgraph Admin["admin 服务（管理后台）"]
        SysAuth["sys_auth_service"]
        SysUser["sys_user_service"]
        SysRole["sys_role_service"]
        SysMenu["sys_menu_service"]
        SysEndpoint["sys_endpoint_service"]
        SysDomain["sys_domain_service"]
        SysOrg["sys_organization_service"]
        SysAccessKey["sys_access_key_service"]
        SysLoginLog["sys_login_log_service"]
        SysOperationLog["sys_operation_log_service"]
        Customer["customer_service"]
        Dashboard["dashboard_service"]
        ScheduledTask["scheduled_task_service"]
        SystemConfig["system_config_service"]
        SystemLog["system_log_service"]
        Events["events / event_handlers"]
    end

    Shared["server/shared<br/>对象存储等基础设施"]
    Helper["helper<br/>db / redis / mongo / hash / config"]
    Notify["notification<br/>邮件 / 短信通知"]

    API -.->|"HTTP 请求"| App
    API -.->|"HTTP 请求"| Admin
    Scheduler -.->|"定时任务"| Account

    Auth --> Verification
    SysAuth --> SysMenu
    SysAuth --> SysEndpoint
    SysUser --> SysRole
    Customer --> Helper
    Dashboard --> ScheduledTask
    Account --> Notify
    Verification --> Notify
    SysAccessKey --> Shared
```

API 与 Scheduler 是后端仅有的两个入口。图中每个节点是一个 service；实线表示调用或依赖，
虚线表示装配关系；`notification` 与 `helper` 是共享模块，不是业务 service。
个别受众内部边（如 `sys_role_service → sys_authorization_service`）未画出，完整清单见下文分组图。

后端仍是单进程部署。跨受众能力放进 `server/shared`（对象存储、短信这类基础设施）或
`server/service/src/helper`，受众只能依赖它们暴露的契约或端口（**绝不互相 import 受众目录**，
由 `server/initialize/tests/public_router_service_injection.rs` 与
`server/service/tests/layering_guard.rs` 守住）；默认装配在
`initialize/src/router_initialization.rs` 的各路由装配点现场完成，
没有全局组合根，也没有集中装配文件。

### app 服务

| 服务 | 职责 |
|---|---|
| `auth_service` | 注册、登录、令牌刷新与登出、密码找回 / 修改、资料维护、验证码发送 |
| `account_service` | 账号注销：申请（冷静期）→ 撤销 → 到期清理与匿名化收尾 |
| `verification_service` | 短信 / 邮件验证码的发送与校验，供注册、登录、找回密码、注销复用 |

新增面向终端用户的能力时，在 `server/service/src/app/` 下按同一形态建目录，并在
`server/api/src/app/`、`server/router/src/app/` 各加一层，路由挂到 `/app/v1` 下。

### admin 服务

| 分组 | 服务 | 职责 |
|---|---|---|
| 身份 | `sys_auth_service` | 后台登录、令牌签发、用户信息与菜单 |
| 授权 | `sys_authorization_service` | 角色 ↔ 接口 / 菜单分配，写 Casbin 策略 |
| 主数据 | `sys_user_service` / `sys_role_service` / `sys_menu_service` / `sys_endpoint_service` / `sys_domain_service` / `sys_organization_service` | 后台账号、角色、菜单、接口、域、组织 |
| 凭证 | `sys_access_key_service` | 开放接口的 AccessKey 与签名校验 |
| 审计 | `sys_login_log_service` / `sys_operation_log_service` / `system_log_service` | 登录日志、操作日志、journald 系统日志 |
| 运营 | `customer_service` / `dashboard_service` / `scheduled_task_service` / `system_config_service` | 平台用户、概览看板、定时任务记录、系统配置白名单 |
| 事件 | `events` / `event_handlers` | 受众内部的领域事件与订阅（如登录成功后写日志） |

后台服务用 `admin` 数据库角色连接，接口全部经过 Casbin 校验，路径以 `/admin` 为前缀。

### 单个服务内部结构

```mermaid
flowchart LR
    Trait["service.rs<br/>T{Name}Service 契约"]
    Input["input.rs"] --> Trait
    Trait --> Output["output.rs"]
    Trait --> Errors["errors.rs"]
    Trait --> Ports["ports.rs<br/>XxxPort"]
    Ports --> Adapters["adapters/<br/>Xxx_adapter.rs"]
    Adapters --> Stores[("PostgreSQL / Redis / OSS")]
    Adapters --> Shared["server/shared / helper"]
    Compose["initialize/router_initialization.rs"] -->|"装配端口实现"| Adapters
```

约定与命名规则见 [后端代码风格](./code-style.md)：契约 `T{Name}Service`、端口 `XxxPort`、
适配器 `Xxx_adapter.rs`、DTO 分 `input.rs` / `output.rs`、错误枚举在 `errors.rs` 里映射业务错误码，
`create_default_*` 工厂只写在 `mod.rs`。目录形态由 `server/service/tests/service_shape_guard.rs` 校验。

## 服务协作：一条完整请求链

以「管理员在后台禁用一个平台用户」为例——模板自带的链路最短，但把框架的四层约束都走了一遍：
Casbin 鉴权、JWT 身份、RLS 连接、操作审计。

```mermaid
sequenceDiagram
    autonumber
    actor Admin as 管理员
    participant MW as 中间件链
    participant API as customer_api
    participant SVC as customer_service
    participant Repo as CustomerRepositoryPort
    participant DB as PostgreSQL(admin 角色)
    participant Audit as 操作审计

    Admin->>MW: PUT /admin/customer/:id/status
    MW->>MW: request id → CORS
    MW->>DB: Casbin 校验（ROLE_SUPER / ROLE_ADMIN + 路径 + 方法）
    MW->>MW: 校验 JWT（audience = management_platform）
    MW->>API: 注入 User
    API->>SVC: update_status(input)
    SVC->>Repo: update_status(user_id, status)
    Repo->>DB: 条件 UPDATE（admin 连接，RLS 允许全表）
    DB-->>Repo: 受影响行
    Repo-->>SVC: 最新账号行
    SVC-->>API: CustomerUserOutput
    API-->>Admin: Res 信封（code / message / data）
    Audit->>DB: 写 sys_operation_log（操作人、模块、动作、前后值）
```

三个容易踩的点：

- **策略缺失表现为 403**，不是 500：新接口要随迁移写进 `casbin_rule`，否则路由存在但进不去；
- **`is_online` 来自 Redis 而不是库**：展示型信号读失败降级为全部离线，不影响列表本身；
- **写操作必须落审计**：`server/core/src/web/operation_log.rs` 的模块规则决定日志归类，
  新模块记得补一条规则，否则日志里会出现「未知模块」。

### 异步收尾

```mermaid
flowchart LR
    S["scheduler"] --> AD["account_service.process_due"]
    AD --> TK["AccountTokenPort<br/>失效登录态"]
    AD --> DB[("PostgreSQL")]
    AD --> LS[("tb_scheduled_task_record")]
```

请求链路只记录事实；到期注销这类批处理由 `scheduler` 调用对应服务完成，
每轮结果写进 `tb_scheduled_task_record`（后台「概览看板」与 `/admin/scheduled-task/records` 读的就是它）。

## 运行时组成

| 组件 | 作用 |
|---|---|
| `rust-web-template-server` | HTTP API 与定时任务（单进程） |
| PostgreSQL | 业务数据、权限策略、计费与审计 |
| PgBouncer | 应用侧连接池；迁移与 root 连接直连 PostgreSQL |
| Redis | 验证码、刷新令牌、nonce、缓存与限流 |
| 阿里云 OSS | 私有对象存储；客户端分片直传 |
| CDN | 文件下载加速与 URL 鉴权 |

## 启动顺序

`server/bin/src/main.rs` 按以下顺序初始化，任一步失败即终止进程：

1. 日志与配置；
2. S3 / OSS；
3. 数据库连接（admin、customer、guest）与连接池；
4. JWT 密钥与 Casbin；
5. Redis 连接能力；
6. 路由、访问密钥与定时任务；
7. 监听 systemd socket 或配置地址，收到 SIGTERM 后优雅关闭。

debug 构建读取 `server/resources/application-dev.yaml`；release 构建固定读取
`server/resources/application.yaml`。测试环境部署时把 `application-test.yaml` 落位成同名文件，不靠环境变量选环境。

## 请求链路

```mermaid
sequenceDiagram
    autonumber
    participant Client as 客户端
    participant Nginx as Nginx
    participant Middleware as 中间件
    participant Handler as API Handler
    participant Service as Service
    participant DB as PostgreSQL
    participant Cache as Redis / OSS

    Client->>Nginx: HTTPS 请求
    Nginx->>Middleware: 转发
    Middleware->>Middleware: CORS / request id
    Middleware->>Middleware: JWT 校验（按路由可选或强制）
    opt 后台路由
        Middleware->>DB: Casbin 策略校验
    end
    Middleware->>Handler: 通过
    Handler->>Service: 调用业务服务
    Service->>DB: 事务 / RLS 身份
    Service->>Cache: 缓存 / 预签名 / 通知
    Service-->>Handler: Service Output
    Handler-->>Client: Res 响应 / AppError
```

- `/app/v1` 面向用户站；登录 / 注册 / 找回密码等公开路由不要求登录。
- `/admin` 面向管理后台；使用独立账号体系与 Casbin 策略。
- 业务服务返回统一的 `Res<T>` / `AppError`，HTTP 状态码由业务错误码映射。

## 数据隔离

数据库使用四个角色，应用不共享同一个高权限连接：

| 角色 | 用途 |
|---|---|
| `root` | 迁移、实体生成、Casbin 策略维护；不处理业务请求 |
| `admin` | 后台业务读写与系统配置 |
| `customer` | 用户自身数据读写 |
| `guest` | 未登录访客；模板里只读系统配置的公开可见项 |

受 RLS 保护的表必须在对应角色的事务中执行，并通过 `db_helper::exec_with_current_config` 设置当前身份。
新增表、授权或策略时修改 `migration/src/roles.sql`，不要为角色变更创建 schema 迁移。详见
[数据库角色](./database-roles.md)。

## 状态与一致性

- 状态由服务端维护：客户端只能上报事实，不能声明状态；状态迁移写在服务里，不散落在 handler。
- 原子扣减、配额抢占、幂等写入使用带条件的单条 SQL 或唯一索引，避免并发超发与重复提交。
- 每个操作在需要时使用数据库事务；跨 OSS 与数据库的步骤按“先可恢复、后确认”的顺序执行，失败由定时任务兜底。
- 对象存储按内容哈希去重（`server/shared/src/oss`）：同一个对象 key 只存一份，引用关系由各业务表维护。

## 定时任务

`server/scheduler` 注册以下任务，执行记录写入 `tb_scheduled_task_record`，并通过 advisory lock 防止多实例重复执行：

| 任务 | 作用 |
|---|---|
| `account_deletion` | 处理注销冷静期结束的账号：失效登录态、清理数据、匿名化收尾 |

加一个定时任务三步：在 `server/scheduler/src/jobs/` 写 `xxx_job.rs`（内部只调用 service，
不直接写 SQL），在 `jobs/mod.rs` 与注册表里登记 cron，跑一次后到后台「概览看板」确认记录落库。
`server/scheduler/src/runner.rs` 负责统一写入执行记录与异常捕获，任务本身不要碰 `tb_scheduled_task_record`。

## 配置与可观测性

- 配置优先级：环境变量 > 配置文件 > 默认值；环境变量使用 `APP__` 前缀、双下划线分隔层级。
- 生产敏感配置由 `/etc/rust-web-template.env` 注入；测试环境使用独立文件与独立凭据。
- 后端提供 `/health` 供发布探活；请求带 request id，关键业务写结构化日志。
- 日志正文使用英文；错误日志必须包含业务上下文，禁止只打印底层错误。
