# 前台站前端（Rust Web Template Web）

`www.example.com` 的唯一前台前端：官网首页、登录注册与用户工作台都在这个项目里。
管理后台在独立的 `admin/` 项目，部署到 `admin.example.com`，不要在本项目里添加后台页面。

## 技术栈

- Vue 3 `<script setup>` + TypeScript + Vite
- Vue Router + Pinia + `@tanstack/vue-query`
- Vant（组件由 `unplugin-vue-components` + VantResolver 自动按需引入）
- Tailwind CSS v4
- 后端 API 客户端统一使用 workspace 内共享的 `api-doc` 包
- PWA（`vite-plugin-pwa`，Workbox generateSW）

## 常用命令

```bash
# 开发（Vite dev server，端口 5183）
pnpm --filter web dev

# 类型检查 + 测试环境构建
pnpm --filter web build:test

# 类型检查 + 生产构建
pnpm --filter web build

# Lint（0 error；camelcase 等合法 warning 允许存在）
pnpm --filter web exec eslint src --ext .ts,.vue
```

本地调试需先启动后端：`make run-server`（debug 模式监听 `http://localhost:9528`）。`web/vite.config.ts`
把 `/app` 代理到 `.env.[mode]` 里的 `VITE_API_PROXY_TARGET`，本地默认指向 `localhost:9528`。

## PWA

- 仅生产构建生效：dev server 不注册 Service Worker，`src/utils/pwa.ts` 里也用 `import.meta.env.PROD` 兜底。
- 更新策略为 `prompt`：新版本就绪时弹 Vant 对话框，用户确认后才刷新，避免操作中途被静默重载。
- 预缓存全部构建产物（js/css/html/图标等），离线打开导航请求回退 `index.html`；
  `/app` 接口是 XHR（非导航请求），不会被缓存接管，登录态与用户数据不落 SW 缓存。
- 图标源是 `public/favicon.svg`：PNG（192/512/maskable/apple-touch-icon）由它渲染生成后提交在 `public/`。
  改 logo 后同步重生成（qlmanage 按 SVG 根标签的 `width/height` 出图，**只改第一个 `<svg>` 标签，
  别动内部 `<rect>`**，否则圆角会错位）：
  1. 圆角版（`pwa-192x192` / `pwa-512x512`）：`sed '1s/width="64" height="64"/width="1024" height="1024"/'`
     → `qlmanage -t -s 1024 -o /tmp 副本.svg` → `sips -z 192 192` / `-z 512 512`；
  2. 全出血版（maskable / apple-touch-icon）：上一条基础上再 `s/rx="15"/rx="0"/`，渲染后直接
     `-z 512 512` / `-z 180 180`（maskable 必须铺满、四角无透明，否则安装后出现白边）。

## 环境配置

- `pnpm --filter web dev` 使用 `.env.development`
- `pnpm --filter web build:test` 使用 `.env.test`
- `pnpm --filter web build` 使用 `.env.production`

| 命令 | `/app` 代理到 |
|------|---------------|
| `pnpm --filter web dev` | 本机后端 `http://localhost:9528` |
| `pnpm --filter web dev --mode test` | `https://api-test.example.com` |
| `pnpm --filter web dev --mode production` | `https://api.example.com` |

三个环境各自的域名写在 `.env.[mode]` 里，测试环境不要指向生产域名。

## 路由与布局

页面入口在 `src/pages/`（`vite-plugin-pages` 按文件路径自动生成路由），布局与登录要求在
`src/router/index.ts` 里按路径统一声明，页面自身不写 route block：

| 布局 | 路径 | 说明 |
|------|------|------|
| `public` | `/` | 官网导航与页脚，无需登录 |
| `blank` | `/404` | 不套工作台壳层 |
| `workspace` | `/dashboard`、`/profile/*`、`/auth/*` | 工作台壳层（侧栏 + 顶栏 + 移动端 tabbar） |

`/home` 收敛到 `/`，`/auth` 收敛到 `/auth/login`。工作台路由与认证页由 `src/utils/seo.ts` 标记
`noindex, nofollow`，公开页保留 title、description 与 canonical；新增公开页时同时补
`pagesSeo` 与 `public/robots.txt`、`public/sitemap.xml`。

## 目录结构

```bash
web/src/
├── pages/              # 页面入口：路径与页面一一对应，只做一层转发
├── parts/              # 页面实现（views / components / stores / hooks）
│   ├── public/         # 官网首页等公开页
│   ├── dashboard/      # 工作台首页
│   ├── auth/           # 登录 / 注册 / 重置密码
│   └── profile/        # 个人中心、资料编辑、账号安全
├── components/         # 全局组件（工作台导航 + public/ 官网导航与页脚）
├── stores/             # 跨页面状态（登录态、顶栏配置）
├── utils/              # 拦截器、认证回跳、SEO、查询缓存、PWA、日志上报等
└── style.css           # 全局样式与设计稿 token
```

新增业务模块时按同样的形状落目录：`src/pages/<模块>/<页面>.vue` 只 import
`src/parts/<模块>/views/<页面>.vue`，模块内的组件、store、hooks 都留在 `parts/<模块>/` 下。

## 相关文档

- 架构与分层：[`docs/src/development/engineering/architecture.md`](../docs/src/development/engineering/architecture.md)
- 域名与多环境：[`docs/src/operations/domains.md`](../docs/src/operations/domains.md)
- 前端部署：[`docs/src/operations/frontend-deploy.md`](../docs/src/operations/frontend-deploy.md)
- 前端质量规范：[`docs/src/development/engineering/code-quality.md`](../docs/src/development/engineering/code-quality.md)
