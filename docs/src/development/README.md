# 技术文档

本目录描述当前实现；未实施方案单独标注「设计中」，实施后并入对应能力文档。通用工程文档集中在
`engineering/`；**产品相关的技术文档按能力分目录**（`10-<domain>/`、`20-<domain>/` …），
按版本记录的技术方案集中在 `iterations/`。模板不带示例业务，这些编号目录留空，加业务时按约定新建。

产品口径见[产品文档](../product/README.md)，部署与运维操作见[后端部署与发布](../operations/deploy.md)。

## 目录结构

```text
development/
├── engineering/            通用工程：架构、接口、代码风格、数据库、OSS、开发流程
├── 10-<domain>/            业务域一（模板不带示例业务，新建时沿用编号前缀）
├── 20-<domain>/            业务域二
└── iterations/             按版本记录的技术方案与实施记录
```

## 技术栈

| 层 | 选型 |
|---|---|
| 后端 | Rust + Axum 0.8 + SeaORM 1.1 + PostgreSQL + Redis |
| 鉴权 | JWT（access + refresh）与 Casbin RBAC（自维护 axum-casbin + sea-orm-adapter） |
| 对象存储 | 阿里云 OSS（S3 兼容）直传；下载按北京时间走 CDN 鉴权或 OSS 闲时直下 |
| 用户站 | Vue 3 + Vite + TypeScript + Vant + Tailwind CSS |
| 管理后台 | Vue 3 + Vite + TypeScript + Naive UI + Tailwind CSS |
| 接口契约 | `utoipa` 生成 OpenAPI，`api-doc` 生成前端 TypeScript 客户端 |

## 系统结构

```mermaid
flowchart LR
    User[用户站] --> API[Axum API]
    Admin[管理后台] --> API
    API --> PG[(PostgreSQL)]
    API --> Redis[(Redis)]
    API -->|签发分片 URL| OSS[(私有 OSS Bucket)]
    User -->|分片直传| OSS
    User -->|鉴权下载| Download[CDN / OSS 闲时直下]
    Download -->|CDN 回源| OSS
```

服务端不中转文件流：上传由客户端直连 OSS，下载由客户端直连 CDN 或闲时直连 OSS；
后端只负责鉴权、元数据与 URL 签名。

全景图、后端架构、服务关系图、单个服务内部结构见
[系统架构](./engineering/architecture.md)。

## 代码组织

| 路径 | 职责 |
|---|---|
| `server/bin` | 进程入口与启动顺序（含 socket activation、优雅停机） |
| `server/initialize` | 配置、数据库、Redis、S3、路由、定时任务初始化 |
| `server/router` | 路由注册，按 `admin` / `app` 两个受众分组 |
| `server/api` | HTTP 处理器与 OpenAPI 定义 |
| `server/service` | 业务逻辑；`admin` 与 `app` 是两个独立受众，`helper` / `notification` 是共享层 |
| `server/model` | SeaORM 实体，由数据库生成，不手改 |
| `server/shared` | 跨受众基础设施（对象存储、短信等）与其端口/适配器 |
| `server/core` | 统一响应、错误、分页、鉴权等 Web 基础类型 |
| `server/scheduler` | 定时任务注册与执行记录 |
| `server/it` | 集成测试基座（真实 Router + 独立测试库） |
| `web/` | 用户站：官网、登录、工作台与账号页 |
| `admin/` | 管理后台，独立域名与登录态 |
| `api-doc/` | OpenAPI 生成的 TypeScript 客户端 |
| `migration/` | schema / 数据迁移与数据库角色脚本 |

## 关键约束

- **受众隔离**：`admin` 与 `app` 服务不能互相导入；跨受众能力放进 `server/shared` 或
  `service/src/helper`，由 `initialize` 的路由装配点显式装配。
- **数据库角色**：root、admin、customer、guest 四类连接；受 RLS 保护的表必须通过
  `exec_with_current_config` 访问。
- **文件不落服务端**：上传只签发分片 URL，下载只签发 CDN URL；OSS Bucket 保持私有。
- **迁移只做增量**：生产发布先迁移、后重启，迁移必须向后兼容；枚举新增值和使用它的 DDL 分文件。
- **配置不写死**：有效期、阈值、开关等运营参数由配置或后台「系统配置」维护，前端读取服务端配置。
- **契约先行**：新接口必须进 OpenAPI，前端只调用 `api-doc` 生成的函数，不手写 URL。

## 文档索引

### 通用工程

- [系统架构](./engineering/architecture.md)：运行时组件、请求链路、数据隔离、定时任务
- [接口约定](./engineering/api.md)：路由、响应、错误码、鉴权与 OpenAPI
- [后端代码风格](./engineering/code-style.md)：端口-适配器、命名、错误与 API 约束
- [数据库角色](./engineering/database-roles.md)：权限、RLS、新增表清单
- [OSS 上传](./engineering/oss-upload.md)：分片直传、秒传、对象回收
- [前端代码质量标准](./engineering/code-quality.md)
- [本地开发](./engineering/getting-started.md)：环境与启动
- [开发工作流](./engineering/workflow.md)：迁移、服务开发、接口生成与检查

运维与配置见[后端部署与发布](../operations/deploy.md)。
