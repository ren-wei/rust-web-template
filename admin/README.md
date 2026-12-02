# 管理后台（Rust Web Template Admin）

`admin.example.com` 的独立管理后台，只包含登录后的运营管理页面；官网、公开页与用户工作台都在 `web/`。

## 技术栈

- Vue 3 `<script setup>` + TypeScript + Vite
- Vue Router + Pinia
- Naive UI（组件由 `unplugin-vue-components` + NaiveUiResolver 自动按需引入）
- Tailwind CSS v4
- 后端 API 客户端统一使用 workspace 内共享的 `api-doc` 包

## 常用命令

```bash
# 开发（Vite dev server，端口 5193）
pnpm --filter admin dev

# 类型检查 + 测试环境构建
pnpm --filter admin build:test

# 类型检查 + 生产构建
pnpm --filter admin build

# Lint（0 error；camelcase 等合法 warning 允许存在）
pnpm --filter admin exec eslint src --ext .ts,.vue
```

本地调试需先启动后端：`make run-server`（debug 模式监听 `http://localhost:9528`）。`admin/vite.config.ts`
把 `/admin` 与 `/app` 代理到 `.env.[mode]` 里的 `VITE_API_PROXY_TARGET`，本地默认指向 `localhost:9528`。

## 路由

后台页面全部在 `src/router/index.ts` 里显式注册，不使用 `vite-plugin-pages`：

| 导航分组 | 路径 |
|----------|------|
| 系统概览 | `/`（概览看板） |
| 系统管理 | `/system/user`、`/system/role`、`/system/route`、`/system/api-endpoint`、`/system/domain`、`/system/organization`、`/system/access-key` |
| 平台用户 | `/business/users`（前台账号的运营视图） |
| 系统设置 | `/settings/system` |
| 审计 | `/audit/login-log`、`/audit/operation-log`、`/audit/system-log` |

登录入口是 `/login`，登录成功默认进入 `/`。不要再加 `/dashboard`、`/home` 之类的别名路径：
菜单（`sys_menu`）与路由表要一一对应，否则授权口径会分叉。
后台只接受管理端令牌（JWT `aud = management_platform`），登录态保存在 `admin.example.com` 的
`localStorage`，与主域前台用户登录态互不共享。

## 移动端

后台在 768px 以下切换为移动布局：侧栏收进抽屉，页面操作区改为纵向排列，弹窗与抽屉占满可用宽度；
数据表保留横向滚动，详情描述改为单列。新增页面沿用同一套断点，不要单独写移动端样式。

## 环境配置

- `pnpm --filter admin dev` 使用 `.env.development`
- `pnpm --filter admin build:test` 使用 `.env.test`
- `pnpm --filter admin build` 使用 `.env.production`

`VITE_WEB_BASE_URL` 是「返回官网」指向的主域前台站（本地 `http://localhost:5183`、测试
`https://www-test.example.com`、生产 `https://www.example.com`）。后台站点全站 `noindex, nofollow`，
`public/robots.txt` 禁止抓取。

## 目录结构

```bash
admin/src/
├── pages/              # 页面入口：路径与页面一一对应
├── parts/              # 业务实现（views / components / hooks / utils）
│   ├── dashboard/      # 概览看板
│   ├── system/         # 系统管理
│   ├── business/       # 平台用户（前台账号）
│   ├── settings/       # 系统设置
│   ├── audit/          # 审计
│   ├── auth/           # 后台登录
│   ├── layout/         # 后台布局、菜单、404
│   └── shared/         # 后台共享组件/工具
├── components/         # Naive UI Provider 等全局组件
├── stores/             # Pinia（auth：管理端 token / 账号信息）
├── router/index.ts     # 路由注册与登录守卫
└── utils/              # axios 拦截器、API 基址
```

## 相关文档

- 管理后台设计：[`docs/src/product/50-admin/README.md`](../docs/src/product/50-admin/README.md)
- 域名与多环境：[`docs/src/operations/domains.md`](../docs/src/operations/domains.md)
- 前端部署：[`docs/src/operations/frontend-deploy.md`](../docs/src/operations/frontend-deploy.md)
- 前端质量规范：[`docs/src/development/engineering/code-quality.md`](../docs/src/development/engineering/code-quality.md)
