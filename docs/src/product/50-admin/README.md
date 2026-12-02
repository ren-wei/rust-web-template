# 管理后台

> 状态：模板内置能力（通知配置、后台登录防撞库等待补）
> 适用端：运营、审计与超级管理员
> 入口：生产 `admin.example.com`，测试 `admin-test.example.com`

## 定位

管理后台是平台内部工具，不面向终端用户。它承担三件事：

- **治理**：用账号、角色、菜单和接口权限控制每个管理员能看什么、能做什么；
- **运营**：查看平台注册用户并做必要处置（启用 / 禁用）；
- **审计**：保留登录、业务操作与系统日志，支持问题追溯。

后台与用户站是两个独立前端、两个独立域名，登录态互不共享。后台只调用 `/admin` 接口；
用户站只调用 `/app` 接口。

## 信息架构

| 分组 | 页面 | 主要用途 |
|---|---|---|
| 系统概览 | 概览看板 | 注册用户 / 登录 / 定时任务指标、趋势与依赖服务健康状态 |
| 平台用户 | 用户管理 | 检索注册用户、查看详情、启用 / 禁用、最近在线 |
| 系统管理 | 系统账号 | 后台管理员账号的增删改查与角色分配 |
| 系统管理 | 角色管理 | 角色维护与权限（接口 / 菜单）分配 |
| 系统管理 | 菜单/路由管理 | 菜单树维护（写接口默认关闭，条目由迁移维护） |
| 系统管理 | 接口权限 | 接口树与角色授权关系查看 |
| 系统管理 | 域管理 | Casbin 域（多租户 / 站点）维护 |
| 系统管理 | 组织管理 | 组织树查看 |
| 系统管理 | 访问密钥 | AccessKey 签发与撤销（开放签名接口用） |
| 系统设置 | 系统配置 | 白名单内的运营可调参数（默认空，新模块自行登记） |
| 审计 | 登录日志 | 后台登录记录与导出 |
| 审计 | 操作日志 | 写操作审计（模块 / 动作 / 前后值）与导出 |
| 审计 | 系统日志 | 读取 journald 里本服务的运行日志 |

## 权限模型

- 认证：`/admin/auth/login` 签发 JWT（`audience = management_platform`），中间件校验后注入 `User`；
- 鉴权：Casbin `keyMatch2`，策略按 `ROLE_SUPER` / `ROLE_ADMIN` + 域（`built-in`）+ 路径 + 方法匹配，
  策略行落在 `casbin_rule`，由迁移维护（见 `development/engineering/api.md`）；
- 数据权限：后台连接使用 `admin` 数据库角色，表级授权与行级安全见 `development/engineering/database-roles.md`；
- 角色语义：`ROLE_SUPER` 全部能力；`ROLE_ADMIN` 面向日常运营，不含账号 / 角色 / 权限维护。

## 新增一个后台模块

1. 后端：在 `server/service/src/admin/` 建 `xxx_service/`（port-adapter 形态，参考 `customer_service`），
   `server/api/src/admin/` 加 `xxx_api.rs`，`server/router/src/admin/` 加 `xxx_route.rs` 并在初始化里注册；
2. 权限：新增一条数据迁移，写入 `ROLE_SUPER` / `ROLE_ADMIN` 的策略（漏配就是 403），
   并把接口登记进 `sys_endpoint`；
3. 前端：`admin/src/parts/<group>/views/` 写视图、`admin/src/pages/<group>/` 放路由包装，
   在 `router/index.ts` 与 `parts/layout/menu.ts` 各加一条；
4. 库：新表要补 `migration/src/schemas/`、`tb.sql`，并在 `roles.sql` 里授权 + 写 RLS 策略，
   跑 `make sync-roles`（`server/it/tests/schema_contract.rs` 会守住这三者的一致性）。
