# AGENTS.md

## 常用命令

```bash
# Rust 后端
make fmt                 # cargo fmt --all
make run-server          # cargo run --bin rust-web-template-server（debug → 端口 9528，使用 application-dev.yaml）
make deps-up             # docker compose up -d --wait（PostgreSQL + PgBouncer + Redis）
make run-migration       # cargo run --bin migration
make migrate-up          # cargo run --bin migration -- up
make migrate-down        # cargo run --bin migration -- down
make test                # cargo test
make build               # cargo build --bin rust-web-template-server --release --no-default-features
make generate-schema-migration name=<table>   # 生成 schema 迁移
make generate-data-migration name=<name>      # 生成数据迁移
make generate-entity                          # 从数据库重新生成 SeaORM 实体

# 前台站（pnpm 工作区，位于 web/；公开页与工作台部署在 www.example.com）
pnpm --filter web dev       # Vite 开发服务器，端口 5183
pnpm --filter web build     # vue-tsc -b && vite build（--mode production）
pnpm --filter web build:test # 用 .env.test 构建（测试环境）

# 管理后台（pnpm 工作区，位于 admin/；admin.example.com）
pnpm --filter admin dev       # Vite 开发服务器，端口 5193
pnpm --filter admin build     # vue-tsc -b && vite build（--mode production）
pnpm --filter admin build:test # 用 .env.test 构建（测试环境）
```

## 架构

**Rust 工作区**，包含 20 个 crate。服务端二进制位于 `server/bin`。配置在编译期选择：`cfg!(debug_assertions)` → `application-dev.yaml`（本机开发 / 集成测试，端口 9528，localhost 数据库），否则使用 `application.yaml`；部署环境由落位脚本按文件名选择（`deploy-release.sh` = production、`deploy-release-test.sh` = test，本机 `scripts/deploy-backend-test.sh` 是 `deploy-backend.sh` 的软链、上传时改名），把对应配置（production → `application.yaml`，test → `application-test.yaml`）落位成 `server/resources/application.yaml`，发布构建的二进制只认这个名字（测试环境配置：端口 10002、`compose-test.yaml` 的依赖端口 15432/16432/16379）。

`server/` 下的关键 crate 边界：
- `bin` —— 程序入口、初始化顺序
- `initialize` —— 配置加载、DB/Redis/Mongo 连接初始化、路由装配
- `api` —— HTTP 处理器定义
- `router` —— 路由注册
- `service` —— 业务逻辑，按 `admin/`、`app/`、`helper/`、`notification/` 拆分；
  跨受众能力放在 `shared/*_service`，每个目录都是普通 service 结构（`service.rs`、`ports.rs`、
  `adapters/`、`errors.rs`；函数形态 SQL 原语放 `sql.rs` / `sql/`）。启动装配在 `server/initialize/src/router_initialization.rs` 各路由装配点现场完成，
  不再有全局组合根，也没有集中装配文件
- `model` —— SeaORM 实体（通过 `make generate-entity` 自动生成）
- `scheduler` —— 定时任务（`registry.rs` 注册、`runner.rs` 轮询与执行记录；`jobs/` 放具体任务）
- `core` —— 共享的 Web/错误类型（`ApiError`、`AppError`）
- `global` —— 全局状态、`project_error!`、`project_warn!` 等宏
- `config`、`constant`、`middleware`、`resource`、`shared`、`utils` —— 支撑 crate；`it` —— 集成测试基座

独立工作区 crate：`axum-casbin`、`sea-orm-adapter`、`xdb`（ip2region）。

**数据库**：PostgreSQL 使用 4 个按角色划分的连接（root、admin、customer、guest）。受 RLS 保护的表必须使用 `db_helper::exec_with_current_config`。

**前台站（`web/`）**：Vue 3 + Vite + Tailwind CSS v4 + Vant（自动导入）。使用 `vite-plugin-pages` 从 `src/pages/` 生成基于文件的路由。同一个 SPA 承载公开首页（`/`）、认证页（`/auth/login`、`/auth/reset-password`）和需登录的工作台（`/dashboard`、`/profile/*`）。`router/index.ts` 的 `WORKSPACE_PREFIXES` 决定哪些路径需要登录，并按 URL 分配 `public` / `blank` / `workspace` 布局；`utils/seo.ts` 让工作台和登录页保持 `noindex`。加业务页面时同步改 `WORKSPACE_PREFIXES` 与 `components/desktop-{sidebar,topbar}.vue` 的导航项。开发服务器把 `/app` 代理到 `VITE_API_PROXY_TARGET` —— `pnpm --filter web dev` → 本地后端（`localhost:9528`），`--mode test` / `--mode production` → 对应环境的 API 域名。

**管理后台（`admin/`）**：Vue 3 + Vite + Tailwind CSS v4 + Naive UI。所有路由都在 `router/index.ts` 中显式注册（不使用 `vite-plugin-pages`）；`/` 是概览仪表盘，唯一登录入口是 `/login`。这里只调用 `/admin` API，在 `admin.example.com` 上保存自己的登录令牌，并通过 `VITE_WEB_BASE_URL` 链接回主站。不要在这里添加面向前台用户的页面或调用 `/app` API。

## 代码风格

- **服务设计**：端口-适配器模式。完整规范见 `docs/src/development/engineering/code-style.md`。每个服务包含 `ports.rs`（trait）、`input.rs` / `output.rs`（DTO）、`adapters/`（端口实现，文件名以 `_adapter.rs` 结尾）、`service.rs`（业务逻辑）、`errors.rs`、`mod.rs`（导出与 `create_*` 工厂）、`README.md`（首行声明形态）。服务形态四选一（完整服务 / 纯端口 / 外部实现契约 / 函数形态原语），由 `server/service/tests/service_shape_guard.rs` 强制执行。
- **分层**：`admin` 与 `app` 是两个平级受众，彼此绝不能互相导入。跨受众能力只放在 `shared/*_service`（模板默认没有该目录，出现第一个共享能力时再建），受众通过 service / port 单向依赖；受众私有的 SQL 留在各自 service 的 `adapters/`，仅 admin 内共享的 SQL 放 `admin/helper/`。服务默认自己持有适配器，共享能力由 `server/initialize` 的路由装配点现场显式装配。
- **错误处理**：每个 service 只能有一个 `{Service}Error`，端口、适配器和 service 统一使用它，禁止另建仓储错误枚举；使用 `thiserror`。所有最终返回 Error 的位置（显式 `return Err` 和 `map_err` 构造错误）都必须先用 `project_error!` 记录包含业务上下文的日志。实现 `ApiError` trait 提供错误码。
- **日志语言**：日志正文使用英文，避免服务器 locale / 编码问题；中文只用于注释和文档。
- **格式化**：`rustfmt.toml` 强制 100 字符宽度、4 空格缩进、`fn_params_layout = "Tall"`。执行 `make fmt`。
- **命名**：服务 trait `T{Name}` 写在 `service.rs`；端口 trait 为 `{Feature}Port`，适配器为 `{Impl}{Feature}Adapter`，错误为 `{Service}Error`。
- **服务 DTO**：输入/输出类型使用 `XxxInput` / `XxxOutput`；`XxxRequest` / `XxxResponse` 中可枚举的字段也必须使用枚举；方法参数命名为 `input`；优先使用领域枚举而不是字符串；纯转换通过 `From` 放在 `output.rs`。端口只能写在 `ports.rs`，绝不能写在 adapter 文件里。
- **前台站规则**（来自 `.clinerules`）：使用 Tailwind CSS 类，优先使用 Vant 组件，Vant 自动导入。不要自动启动开发服务器。

## 环境

前置条件：Docker（Compose v2）。依赖（PostgreSQL 13+、PgBouncer、Redis 6+）通过 `make deps-up`
运行在容器中（见 `compose.yaml`，端口只绑定 `127.0.0.1`）；Rust 服务本身始终作为宿主机进程运行 ——
开发时 `make run-server`，生产使用 systemd（`deploy/production/rust-web-template-deps.service`
保持依赖运行）。YAML 配置值可被 `APP__*` 环境变量覆盖（嵌套键之间用双下划线，例如
`APP__CUSTOMER_DATABASE__URL`；生产通过 `/etc/rust-web-template.env` 注入）。

Rust 工具链由 `rust-toolchain.toml` 固定（1.98.1）；`make fmt` 的输出依赖该 rustfmt 版本，
因此只能在同时执行完整 `cargo fmt --all` 时升级工具链。

## 数据库迁移

Schema 迁移放在 `migration/src/schemas/`，数据迁移放在 `migration/src/datas/`。实体重新生成：
`make generate-entity` 从根库 URL 读取。

- **模型实体是生成的，不能手改。** `server/model/src/entities/` 下的文件（包括
  `sea_orm_active_enums.rs` 中的枚举）由 `make generate-entity` 生成，绝不能手动修改。
- 任何数据库变更后，先执行对应迁移，再运行 `make generate-entity` 并提交重新生成的文件；
  生成实体必须与 `migration/src/tb.sql` 保持一致。
- **迁移必须向后兼容（expand/contract）。** 生产部署会在重启旧二进制之前执行
  `rust-web-template-migrate up`（见 `docs/src/operations/deploy.md`「迁移与兼容性」），
  因此旧版本仍要在新 schema 上继续服务：只做增量变更（新表、可空或有默认值的列、索引 ——
  大表使用 `CONCURRENTLY`）。重命名、删除和收紧约束放到后续版本，等新代码上线且不再需要回滚之后再做。
- **枚举新增值和使用该值的 DDL 必须拆到不同迁移文件。** `up` 会
  **一个迁移一个事务**执行（`migration::up_all` —— `src/main.rs` 自己实现 `up`，不委托给
  `cli::run_cli`，`server/it/src/harness/db.rs` 使用同一个函数）。PostgreSQL 不允许在同一事务中
  使用由 `ALTER TYPE ... ADD VALUE` 新增的枚举值
  （`ERROR: unsafe use of new value "..." of enum type ...`），因此枚举值放在一个迁移里，
  所有引用它的内容（部分索引条件、`CONCURRENTLY` 索引 —— 后者根本不能在事务内执行）放到下一个迁移。
  在同一个文件里新增并使用枚举值会让所有 `up` 失败，包括全新安装。执行中途失败时，已提交的迁移
  会保持已应用状态（版本已经写入 `seaql_migrations`），下一次 `up` 从那里继续，因此上面的
  expand/contract 规则是硬性要求。
- **角色/权限变更不是迁移。** 数据库角色、授权和 RLS 策略只由 `migration/src/roles.sql` 管理；
  直接编辑该文件，并以 `root` 超级用户身份执行（`compose.yaml` 使用 `POSTGRES_USER=root`
  创建容器，因此 root 是实例超级用户；脚本幂等，可安全重复执行）。不要为角色/权限变更创建
  schema 或数据迁移文件。
  `roles.sql` 必须对 `root` 保持不干预：它只创建/更新 `admin`/`customer`/`guest`，
  回收和授权两部分也只覆盖这三个角色。`root` 永远不会被 `CREATE`/`ALTER`/`DROP`，
  密码不会被修改，也不会获得任何 `GRANT` —— 它是超级用户和业务对象所有者，这两种能力都是隐含的。
  唯一涉及 root 的语句是只读检查，以及两个有意保留的例外：`ALTER ... OWNER TO root` 兜底
  （对象所有权，不是角色）和为 PgBouncer `auth_query` 执行的
  `GRANT EXECUTE ON FUNCTION pgbouncer_auth`。
  生产部署会在迁移后立即重新应用 `roles.sql`（单事务，`psql -1`），因为新建表需要重新授权；
  该文件中的 `v_*_password` 值必须与 `APP__*_DATABASE__URL` 连接串保持一致 ——
  两者不一致时 `scripts/deploy-release.sh` 会中止。

## UI 设计

模板不带设计稿。若为新项目引入设计资料，放在 `design/` 并按平台组织，同时在本文件登记入口。
