# Rust Web Template

<p align="center">
  <a href="#简介">简介</a> •
  <a href="#特性">特性</a> •
  <a href="#快速开始">快速开始</a> •
  <a href="#加自己的业务">加自己的业务</a> •
  <a href="#部署">部署</a> •
  <a href="#文档">文档</a> •
  <a href="#技术栈">技术栈</a> •
  <a href="#许可证">许可证</a>
</p>

## 简介

一个 **Rust（Axum + SeaORM）后端 + Vue 双前端（前台站 / 管理后台）** 的全栈应用模板。
它把「与业务无关的框架部分」沉淀成可复用的底座：认证与鉴权、多数据库角色与行级安全、审计日志、
定时任务、系统配置、集成测试基座、OpenAPI 类型生成，以及从本机启动到 systemd 上线的完整发布链路。

模板**不带示例业务**：只有 `tb_user`（平台账号）+ 系统管理这一套最小闭环，用来证明每一层是通的。
fork 之后按自己的领域加表、加服务、加页面即可，框架层不用重新踩坑。

## 特性

- **双受众 API**：`/app`（前台用户）与 `/admin`（管理后台）两套路由、两套 JWT、互不越权，由 `layering_guard` 测试守住
- **权限**：Casbin RBAC（`axum-casbin` + `sea-orm-adapter`），菜单授权与接口授权两套，角色-权限在后台可视化维护
- **安全**：密码加密存储、登录失败锁定、邮箱/短信验证码、AccessKey HMAC 签名（对外开放接口）、CORS
- **数据**：SeaORM 迁移（expand/contract）、按角色划分的 4 个数据库连接（root / admin / customer / guest）+ PostgreSQL RLS
- **可观测**：操作日志、登录日志、系统日志（journalctl）三类审计，统一响应体与错误码分段
- **异步能力**：定时任务注册表 + 执行记录，失败可重试与告警邮件
- **对象存储**：OSS/S3 端口-适配器抽象，分片直传、CDN URL 鉴权与闲时直下路由
- **工程**：`make` 统一入口、OpenAPI → `api-doc/` 生成前后端共享类型、mdBook 文档、本机脚本发布
- **测试**：`server-it` 集成测试基座（真实库 + 假 OSS），迁移与 RLS 都有回归

<!-- INIT-DOC-BEGIN -->
## 初始化新项目（init.sh）

拿到模板第一步运行根目录的 `init.sh`，交互式输入**项目名称、描述、作者、邮箱、主站（前台）域名、后台初始密码**，脚本会自动：

- 按锚点批量替换全仓：项目名三种形态（kebab / snake / 显示名）、主域及按约定派生的 www/admin/api/resource 站点与 OSS 资源域名（测试主站用 `test.主域`、其余测试加 `-test` 后缀，单级子域一张泛域名证书全覆盖；结束时输出派生清单，供配 DNS、证书与 CDN 回源）、描述与作者信息（含 LICENSE 版权行、`deploy/` 单元文件名与 `/opt`、`/etc`、数据库名等派生位置）；
- 设置后台 `root` 初始密码时用 `server-utils` 的 `gen-password` 重新生成 argon2id 种子哈希（并同步 it 测试的 `ADMIN_PASSWORD`），留空则保持默认弱口令并提醒首登修改；
- 删除 `.git` 重新初始化仓库，提交第一条 `init` commit；
- 删除 `init.sh` 与本章说明，留下干净的项目直接开发。

```bash
bash init.sh            # 交互模式；--dry-run 只预览，--yes 跳过确认
```

不运行 `init.sh` 也能直接沿用模板开发，只是项目名与站点域名保持模板占位值。
<!-- INIT-DOC-END -->

## 快速开始

需要 Rust 1.98.1（由 `rust-toolchain.toml` 固定）、Docker Compose v2，以及前端所需的 Node.js + pnpm 10：

```bash
make run-server     # 自动准备依赖/迁移/角色，服务在 http://localhost:9528 启动
```

`make run-server` 会按 `deps-up → migrate-up → sync-roles` 补齐前置（各步幂等，并用 stamp 文件跳过未变更的部分）；
连接外部数据库时用 `AUTO_DEPS=0` 跳过自动拉起 compose 依赖。

前端本地开发（在仓库根目录另开终端）：

```bash
pnpm install             # 一次装齐 web / admin / api-doc 三个包
pnpm --filter web dev    # 前台站 http://localhost:5183
pnpm --filter admin dev  # 管理后台 http://localhost:5193
```

内置账号、端口、配置覆盖方式见
[本地开发起步](docs/src/development/engineering/getting-started.md)。

## 目录结构

```text
server/            Rust 工作区（bin / initialize / router / api / service / model / scheduler / it ...）
migration/         SeaORM 迁移 + roles.sql（角色与 RLS）+ tb.sql（schema 快照）
web/               前台站（Vue 3 + Vite + Vant）
admin/             管理后台（Vue 3 + Vite + Naive UI）
api-doc/           OpenAPI 与生成的前端类型（`make generate-openapi`，不要手改）
docs/              mdBook 文档站（产品 / 工程 / 运维 / 测试）
deploy/            systemd 单元与落位配置
scripts/           发布脚本（打包、上传、迁移、健康检查、回滚）
```

## 加自己的业务

模板留好的最短路径，一个领域模块大致这样落：

1. `migration/src/schemas/` 加建表迁移（新枚举与使用该枚举的 DDL 拆成两个文件），再 `make generate-entity`；
2. 需要新角色可见的表，改 `migration/src/roles.sql` 并 `make sync-roles`；
3. `server/service/src/{app,admin}/{name}_service/` 写服务（端口-适配器，形态由 `service_shape_guard` 校验）；
4. `server/api/src/{app,admin}/{name}_api.rs` + `server/router/src/...` 注册路由，补 OpenAPI 注解；
5. `make generate-openapi` 生成 `api-doc/`，前端用生成的类型接页面；后台菜单在 `sys_menu` 里配置即可出现。

细节与检查清单见 [开发工作流](docs/src/development/engineering/workflow.md)。

## 部署

测试与生产都由本机手动运行仓库脚本发布：构建、上传、迁移、落位、探活全部由脚本完成，没有自动部署流水线。

| 环境 | 命令 | 部署内容 | 服务器地址 |
|------|------|----------|------------|
| 测试 | `bash deploy.sh test` | 测试后端、测试前台站、测试后台 | `TEST_SITE_HOST` |
| 生产 | `bash deploy.sh prod` | 生产后端、生产前台站、生产后台 | `SITE_HOST` |

- 功能分支按 `feature/* → test → master` 验收；合并到 `test` 后由本机手动发布测试环境。
- 发布要求当前提交正好在 tag 上且工作区干净；生产 tag 必须等于 `v` + `Cargo.toml` 的 workspace 版本，workspace 版本带预发布后缀时 tag 也带相同后缀。
- 推荐用 `make version patch` 打版本（递增前后端版本、提交并打 `v<版本>` tag），随后直接 `bash deploy.sh prod`；手动创建 tag 时同样必须与 workspace 版本一致。
- 只发布某个组件时，单独执行 `scripts/deploy-backend{,-test}.sh`、`scripts/deploy-web{,-test}.sh`、`scripts/deploy-admin{,-test}.sh`；测试环境免 tag 发布设置 `ALLOW_UNTAGGED=1` 与 `EXPECTED_COMMIT=<sha>`。
- 后端发布会在重启前执行数据库迁移与 `roles.sql`，落位后做启动探活，探活失败自动回滚到上一个二进制。

各部分细节见 [后端部署与发布（手动）](docs/src/operations/deploy.md)、
[前端部署与发布（手动）](docs/src/operations/frontend-deploy.md) 与
[域名与多环境约定](docs/src/operations/domains.md)。

## 文档

完整文档在 `docs/`（mdBook），入口 [docs/src/README.md](docs/src/README.md)。
本地预览先做一次 `cargo install mdbook mdbook-mermaid && mdbook-mermaid install docs`，再 `mdbook serve docs --open`。

- [技术文档总览](docs/src/development/README.md)：系统架构、代码组织与各能力技术方案
- [本地开发起步](docs/src/development/engineering/getting-started.md) / [开发工作流](docs/src/development/engineering/workflow.md)：环境要求、启动与提交规范
- [数据库角色设计](docs/src/development/engineering/database-roles.md)：四角色与 RLS 为什么要这么拆
- [后端部署](docs/src/operations/deploy.md) / [前端部署](docs/src/operations/frontend-deploy.md) /
  [环境变量与配置](docs/src/operations/env-config.md)
- 接口约定（统一响应格式与错误码）见[接口约定](docs/src/development/engineering/api.md)；类型定义在
  `api-doc/`（由 `make generate-openapi` 生成，不要手改）

## 技术栈

- **语言**: Rust（edition 2024，工具链由 `rust-toolchain.toml` 固定）
- **Web 框架**: Axum
- **ORM**: SeaORM
- **数据库**: PostgreSQL（+ PgBouncer）
- **缓存**: Redis
- **认证**: JWT
- **权限**: Casbin
- **日志**: tracing
- **配置**: YAML（可被 `APP__*` 环境变量覆盖）
- **前台站**: Vue 3 + Vite + Vant（`web/`，官网、公开页与工作台同域）
- **管理后台**: Vue 3 + Vite + Naive UI（`admin/`，独立域名）

## 贡献

欢迎提交 Issue 与 Pull Request；分支与提交规范、提交前检查见
[工作流 → Git 规范](docs/src/development/engineering/workflow.md#git-与发布)。

## 许可证

本项目采用 Apache License 2.0 许可证 - 查看 [LICENSE](LICENSE) 文件了解详情
