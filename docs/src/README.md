# Rust Web Template 文档

欢迎阅读 Rust Web Template 项目文档。本目录使用 [mdBook](https://rust-lang.github.io/mdBook/) 管理文档站点：

```bash
mdbook serve docs      # 本地预览
```

前置一次性安装（`docs/mermaid.min.js` 与 `mermaid-init.js` 由工具生成、不入库，
见 `docs/.gitignore`）：

```bash
cargo install mdbook mdbook-mermaid
mdbook-mermaid install docs   # 补齐 mermaid 资源，否则流程图不渲染
```

## 这是什么

一个 **Rust（axum + SeaORM）后端 + Vue 双前端（管理后台 / 用户站）** 的全栈应用模板：
把「与业务无关的框架部分」——认证与 Casbin 鉴权、多数据库角色与行级安全、操作审计、AccessKey 签名、
定时任务与执行记录、系统配置白名单、集成测试基座、从本机启动到 systemd 发布的全链路——
连同原有的代码风格与约定一起保留下来，作为新项目的起点。

不带示例业务模块：`tb_user`（平台账号）+ 系统管理是模板自带的最小闭环，其余靠你自己加。

## 阅读顺序

1. [本地开发](./development/engineering/getting-started.md)：把仓库跑起来（`make run-server`）。
2. [系统架构](./development/engineering/architecture.md)：分层、受众与依赖方向。
3. [接口约定](./development/engineering/api.md) 与 [后端代码风格](./development/engineering/code-style.md)：写代码前先对齐口径。
4. [数据库角色设计](./development/engineering/database-roles.md)：`admin` / `customer` / `guest` 三角色与 RLS。
5. [开发工作流](./development/engineering/workflow.md)：加一个模块要动哪些文件、跑哪些校验。
6. [运维与配置](./operations/env-config.md) → [后端部署与发布](./operations/deploy.md)：三套环境与发布链路。

## 文档导航

- 产品文档
  - [产品文档总览](./product/README.md)
  - [管理后台](./product/50-admin/README.md)
- 技术文档
  - [技术文档总览](./development/README.md)
  - 通用工程
    - [系统架构](./development/engineering/architecture.md)
    - [接口约定](./development/engineering/api.md)
    - [后端代码风格](./development/engineering/code-style.md)
    - [数据库角色设计](./development/engineering/database-roles.md)
    - [阿里云 OSS 预签名上传](./development/engineering/oss-upload.md)
    - [前端代码质量标准](./development/engineering/code-quality.md)
    - [本地开发](./development/engineering/getting-started.md)
    - [开发工作流](./development/engineering/workflow.md)
- 运维与配置
  - [环境变量与配置](./operations/env-config.md)
  - [域名与多环境约定](./operations/domains.md)
  - [后端部署与发布（手动）](./operations/deploy.md)
  - [前端部署与发布（手动）](./operations/frontend-deploy.md)
  - [OSS 下载：CDN 鉴权与北京时间闲时直下](./operations/oss-cdn.md)
- 测试文档
  - [测试文档总览](./testing/README.md)
  - [03 管理后台](./testing/03-管理后台.md)
  - [04 异常与边界场景](./testing/04-异常与边界场景.md)

## 目录结构

```text
docs/
├── book.toml            mdBook 配置
└── src/
    ├── README.md        本文件（文档首页）
    ├── SUMMARY.md       mdBook 侧边栏（新增文档要在这里登记）
    ├── product/         产品口径：能力、边界、验收标准
    ├── development/     技术方案：架构、接口、代码风格、工程实践
    ├── operations/      运维：配置、域名、部署与发布
    └── testing/         测试：用例清单与缺陷记录
```

## 文档约定

- 一个能力一篇文档，**文档名用能力名而不是版本号**；版本信息写进文档头部的状态行。
- 产品文档不写实现细节，技术文档不重复产品口径，两边靠相对链接互相引用。
- 改代码的同时改文档：`AGENTS.md` 把「文档与代码同步」列为硬性要求。
