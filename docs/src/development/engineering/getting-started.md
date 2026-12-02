# 本地开发

以下命令都在仓库根目录执行。部署见[后端部署](../../operations/deploy.md)与
[前端部署](../../operations/frontend-deploy.md)。

## 环境要求

- Rust 1.98.1：由 `rust-toolchain.toml` 固定；不要用其他版本格式化代码。
- Docker 与 Compose v2：PostgreSQL、PgBouncer、Redis 由 `compose.yaml` 启动。
- Node.js 与 pnpm 10：用于 `web/`、`admin/` 与 `api-doc/`。
- 发布打包另需 Linux musl 交叉工具链；本机原生二进制不能直接部署到服务器。

## 启动后端

```bash
make run-server
```

该目标会依次执行 `deps-up → migrate-up → sync-roles → seed-builtin-templates`，各步骤幂等。
服务默认监听 `http://localhost:9528`，debug 构建读取 `server/resources/application-dev.yaml`。

只准备依赖、不启动服务：

```bash
make dev-ready
```

连接外部数据库时跳过 compose：

```bash
AUTO_DEPS=0 make run-server
```

分步排障：

```bash
make deps-up
make migrate-up
make sync-roles
make seed-builtin-templates
```

## 启动前端

```bash
pnpm install             # 首次拉仓库后装齐 web / admin / api-doc
pnpm --filter web dev    # http://localhost:5183
pnpm --filter admin dev  # http://localhost:5193
```

接口代理与域名约定见[域名与多环境约定](../../operations/domains.md)。

## 数据库角色

`admin`、`customer`、`guest` 三个角色与 RLS 策略由 `migration/src/roles.sql` 创建。应用启动前必须完成
`make sync-roles`；`make run-server` 已自动处理。角色权限、RLS 与新增表要求见
[数据库角色](./database-roles.md)。

## 接手模板后要替换的占位符

模板刻意留了占位值，起新项目时先全局替换，否则发布脚本会直接拦下来：

| 占位值 | 位置 | 说明 |
|--------|------|------|
| `CHANGE_ME` | `server/resources/application*.yaml` | `jwt_secret`、SMTP 密码等密钥。生产用 `APP__JWT__JWT_SECRET` 注入更稳妥 |
| `example.com` | 配置、`docs/`、`web/` 与 `admin/` 的文案 | 换成自己的主域；`deploy.sh` 与 `scripts/verify-*.sh` 的域名断言同步改 |
| `your-org` | `application*.yaml` 的 `jwt.issuer`、仓库地址 | issuer 参与 JWT 校验，改了要重新登录 |
| `rust-web-template` / `Rust Web Template` | crate 名、systemd 单元、`deploy/`、`scripts/` | 改名要连带 `PROJECT_NAME`（`Makefile`）、单元文件名与 `/etc/<name>.env` |

模板只内置一个后台账号 `root`（`ROLE_SUPER`），用的是种子口令：
**任何能被外部访问的环境都要先改掉它的密码**，再按最小权限自建角色与账号；
低权限账号不要用 `root` 顶替，也不要在对外环境沿用种子口令。

## 下一步

- [开发工作流](./workflow.md)：迁移、服务开发、接口生成与检查
- [系统架构](./architecture.md)：运行时组件与关键约束
- [后端代码风格](./code-style.md)
- [测试文档](../../testing/README.md)
