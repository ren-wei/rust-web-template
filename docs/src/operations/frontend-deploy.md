# 前端部署与发布（手动）

主域 `www.example.com` 只部署 `web/` 一个前台站前端，后台 `admin.example.com` 只部署 `admin/`。
两边都是纯静态产物，按域名放到 `/var/www/<域名>/`（root 属主，目录 755、文件 644），与应用目录
`/opt/rust-web-template` 无关；动态接口统一走独立 API 域名（`VITE_API_BASE_URL`），页面域名只做静态文件与 SPA 回退。
域名清单、nginx 站点配置与证书见[域名与多环境约定](./domains.md)；后端自身的部署见
[后端部署与发布](./deploy.md)。

## 发布方式

**发布全部在本机手动执行**：构建、上传、站点目录增量落位与校验都由仓库脚本完成，没有自动部署流水线。

| 站点 | 测试环境发布 | 生产环境发布 |
|---|---|---|
| 前台站 | `bash scripts/deploy-web-test.sh` | `bash scripts/deploy-web.sh` |
| 后台 | `bash scripts/deploy-admin-test.sh` | `bash scripts/deploy-admin.sh` |

前后端同版一起发用根目录的 `bash deploy.sh test|prod`。各脚本在本机构建对应环境模式
（`build:test` / `build`）后上传；已有产物要重发时加 `--skip-build`。

## 手动发布

### 一键部署（已有环境）

前后端一起发（同一版）时用仓库根目录的 `deploy.sh`：

```bash
bash deploy.sh test   # 后端 + 前台站 + 后台 → 测试环境
bash deploy.sh prod   # 后端 + 前台站 + 后台 → 生产环境
```

脚本依次打包、发后端、发前台站、发后台，每步打印说明、任一步失败即中止；单独发布组件不经过这个脚本。
一键部署面向已经完成首次部署和站点配置的环境。

执行前需满足以下依赖：

- 本机已安装 Rust 1.98.1、目标平台 musl 交叉工具链、Node.js、pnpm，并已在 `web/`、`admin/` 执行 `pnpm install`；
- 本机具备 `ssh`、`scp`、`tar`、`curl`，可免交互登录目标机并执行远端 `sudo`；
- 生产设置 `SITE_HOST`，测试设置 `TEST_SITE_HOST`，格式为 `user@host`；
- 工作区干净且当前提交在 tag 上；测试手动免 tag 需设置 `ALLOW_UNTAGGED=1` 与 `EXPECTED_COMMIT=<sha>`；
- 目标机已完成首次部署，应用目录、systemd 单元、Compose、环境变量文件、nginx 根目录与站点权限均已配置。

完整依赖表见[后端部署与发布](./deploy.md)的“一键部署（已有环境）”。

### 分步部署

以下流程用于首次部署、分步日常发布与紧急回滚。四个发布脚本都在**本机**执行：构建 → tar 上传 → 服务器上稳定目录增量更新
（先覆盖 `assets/` 与其他静态文件，最后用同文件系统内的原子 `mv` 替换 `index.html`；替换后检查首页，
前台站还额外探一个深层路由（`/auth/login`），检查失败自动恢复旧 `index.html`）。

| 站点 | 构建 | 产物 | 测试环境手动发布 | 生产环境手动发布 |
|------|------|------|------------------|------------------|
| 前台站 | `pnpm --filter web build:test`（生产：`pnpm --filter web build`） | `web/dist` | `bash scripts/deploy-web-test.sh` | `bash scripts/deploy-web.sh` |
| 后台 | `pnpm --filter admin build:test`（生产：`pnpm --filter admin build`） | `admin/dist` | `bash scripts/deploy-admin-test.sh` | `bash scripts/deploy-admin.sh` |

旧版本带内容哈希的 assets 不删除，避免已打开的旧 `index.html` 懒加载未访问页面时请求不到旧 chunk；
旧资源暂时不做清理，后续再按保留期处理。
服务器地址取自环境变量（测试 `TEST_SITE_HOST`，生产 `SITE_HOST`），`--skip-build` 只发已有产物，
`TEST_SITE_ROOT` / `SITE_ROOT` 或 `--root` 覆盖目标目录（默认测试 `/var/www/www-test.example.com`、
`/var/www/admin-test.example.com`，生产 `/var/www/www.example.com`、
`/var/www/admin.example.com`）。
与后端一样，本机发布默认要求当前提交正好在某个 tag 上、且工作区干净（前端版本号由构建时从仓库根
`Cargo.toml` 注入）；测试环境免 tag 发布用 `ALLOW_UNTAGGED=1` + `EXPECTED_COMMIT=<sha>` 绑定提交，
生产仍要求精确 tag。生产脚本还会拒绝以测试站点目录为发布目标（走错脚本直接中止）。

#### 单独发布

```bash
# 本机（仓库根目录）
bash scripts/deploy-web-test.sh     # 前台站 → https://www-test.example.com
bash scripts/deploy-admin-test.sh   # 后台   → https://admin-test.example.com
bash scripts/deploy-web.sh          # 前台站 → https://www.example.com（生产，地址取 SITE_HOST）
bash scripts/deploy-admin.sh        # 后台   → https://admin.example.com（生产，地址取 SITE_HOST）
```

要透传开关（`--skip-build` / `--skip-migrate` …）或只发其中一个站点时，仍用上面这些单独脚本。

发版前先打版本：`make version patch`（等价于 `bash scripts/version.sh <major|minor|patch|prerelease>`），
把后端与前端版本一起递增、提交并打 `v<版本>` 标签。

## 产物自检

- 前台站构建模式决定产物里的 API 域名（`build:test` → `https://api-test.example.com`，
  `build` → `https://api.example.com`，取自 `.env.test` / `.env.production`）。
  `deploy-web-test.sh` 会拦截指向生产主域或生产 API 的包，`deploy-web.sh` 反向拦截测试域名与本机地址。
- 后台构建必须直连对应环境的 API 域名；`deploy-admin-test.sh` / `deploy-admin.sh` 会拦截反向产物。
- 后台包不得包含 `www.example.com/home` 或前台站路由；前台站包不得包含后台域名与后台页面。
  脚本在发布前直接中止。
- `web/` 与 `admin/` 都要执行 `vue-tsc -b`，类型检查不过不会产出可发布包。

## 注意事项

- 主域与后台是**两个独立构建**：主域不要再部署 `admin/dist`，后台也不要部署 `web/dist`。
- 生产站点的 nginx `root` 必须与脚本目标目录一致；发版后页面没变化时先执行
  `sudo nginx -T | grep -F 'root /var/www'` 核对。
- `/home` 在 nginx 层 308 到 `/`；主域其他路径交给 SPA 的 `try_files`。`/auth` 由前端短地址收敛到
  `/auth/login`，不涉及后台登录。
- 后台域名建议加一层访问控制（Basic Auth 或 IP 白名单）并配置 `X-Robots-Tag: noindex, nofollow`；
  后台自带的 `robots.txt` 也会返回 `Disallow: /`。
