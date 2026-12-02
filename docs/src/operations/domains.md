# 域名与多环境约定

## 域名矩阵

产品按**产品名做命名空间**，平台与环境的层级固定。主域只承载前台侧，管理后台独立成子域：

| 角色 | 生产 | 测试 | 前端项目 |
|------|------|------|----------|
| 官网、公开页、登录与用户工作台 | `www.example.com` | `www-test.example.com` | `web/` |
| 管理后台 | `admin.example.com` | `admin-test.example.com` | `admin/` |
| API | `api.example.com` | `api-test.example.com` | 无 |
| 文件直链（OSS 加速域名 / CDN） | `resource.example.com` | `resource-test.example.com` | 无 |

一个产品只占三类域名：页面（前台站）、后台、API。不引入按端（H5 / PC / App）拆分的子域名，
也不在页面域名上反代动态接口。API 路径为 `/app/v1/...` 与 `/admin/...`，只属于 `api.` 域名。

未来新增产品沿用同一规则，例如 `notes.example.com` 为主站、`admin.notes.example.com` 为后台、`api.notes.example.com`
为接口，测试环境统一加 `test.` 前缀。

## 环境隔离清单

测试环境**必须**与生产隔离以下资源，否则会出现“测试数据写进生产”或“测试签发的令牌在生产可用”：

| 项目 | 生产 | 测试 | 说明 |
|------|------|------|------|
| 后端端口 | `10001` | 例如 `10002` | 同机部署时用不同端口，或直接分机器 |
| 数据库 | 生产库 | 独立 database 或独立实例 | 不要与生产共库 |
| Redis | db N | 另一个 db 或另一个实例 | 验证码、令牌、限流键会互相覆盖 |
| OSS Bucket | 生产 Bucket | 独立 Bucket | 否则测试文件会写进生产存储 |
| `APP__JWT__JWT_SECRET` | 生产密钥 | 独立密钥 | 避免测试令牌在生产可用 |
| 访问控制 | 公网 | Basic Auth 或 IP 白名单 | 测试环境不应被搜索引擎抓取或被随意注册 |

测试环境还应在响应头加 `X-Robots-Tag: noindex` 并提供屏蔽爬虫的 `robots.txt`。

## 前端构建与环境变量

`web/` 与 `admin/` 的差异都通过 Vite 的 `--mode` 与 `.env.[mode]` 文件区分（`vite.config.ts` 用
`loadEnv(mode, __dirname, "VITE_")` 读取）：

| 文件 | 对应命令 |
|------|----------|
| `web/.env.development` | `pnpm --filter web dev` |
| `web/.env.test` | `pnpm --filter web build:test` / `pnpm --filter web dev --mode test` |
| `web/.env.production` | `pnpm --filter web build` / `pnpm --filter web dev --mode production` |
| `admin/.env.development` | `pnpm --filter admin dev` |
| `admin/.env.test` | `pnpm --filter admin build:test` / `pnpm --filter admin dev --mode test` |
| `admin/.env.production` | `pnpm --filter admin build` / `pnpm --filter admin dev --mode production` |

### 接口基址与 dev server 代理

构建产物通过 `VITE_API_BASE_URL` 直连独立 API 域名；开发态该值为空，继续由
`VITE_API_PROXY_TARGET` 把 `/app`（前台站）与 `/admin`（后台）代理到 API 域名。
这样本地开发（包括手机通过局域网 IP 访问 dev server）仍是同域请求，不需要 CORS。

| 命令 | 代理到 |
|------|--------|
| `pnpm --filter web dev` | 本机后端 `http://localhost:9528`（`/app`） |
| `pnpm --filter web dev --mode test` | `https://api-test.example.com`（`/app`） |
| `pnpm --filter web dev --mode production` | `https://api.example.com`（`/app`） |
| `pnpm --filter admin dev` | 本机后端 `http://localhost:9528`（`/admin`、`/app`） |
| `pnpm --filter admin dev --mode test` | `https://api-test.example.com`（`/admin`、`/app`） |
| `pnpm --filter admin dev --mode production` | `https://api.example.com`（`/admin`、`/app`） |

| 构建模式 | `VITE_API_BASE_URL` |
|----------|---------------------|
| development | 留空（走 dev proxy） |
| test | `https://api-test.example.com` |
| production | `https://api.example.com` |

连测试/生产环境时页面仍跑在 `localhost:5183`（前台站）或 `localhost:5193`（后台），通过各自的
`.env.[mode]` 同时切换接口代理与 API 基址，前端代码无需修改；代理目标缺失时回退到本地后端并给出提示。
测试 API 域名必须保持不使用 Basic Auth，否则浏览器发出的 `Authorization: Bearer <token>` 会被 nginx 的
Basic Auth 拒绝（Basic 与 Bearer 无法同时放在一个 `Authorization` 头里）。

### 前台站用到的变量

```bash
VITE_API_PROXY_TARGET=http://localhost:9528
VITE_API_BASE_URL=                      # development 留空
VITE_SLS_BASE_URL=https://rust-web-template.cn-hangzhou.log.aliyuncs.com
VITE_SLS_LOGSTORE=rust-web-template-web
```

- `VITE_API_BASE_URL` 只影响构建产物：development 留空走代理，test / production 填对应 API 域名，
  测试包不得带生产域名，`scripts/verify-web-dist.sh` 在发布前拦截。
- `VITE_SLS_*` 是前端日志上报（WebTracking）的目标；未配置时静默跳过上报。

### 后台用到的变量

| 变量 | 作用 | 取值 |
|------|------|------|
| `VITE_API_PROXY_TARGET` | 只影响 dev server：`/admin`、`/app` 代理到哪个 API 域名 | development → 本机 `http://localhost:9528`；test / production → 对应 API 域名 |
| `VITE_API_BASE_URL` | 构建产物直连的 API 基址 | development → 留空（走代理）；test / production → 对应 API 域名 |
| `VITE_WEB_BASE_URL` | 「返回官网」指向的主域前台站 | development → `http://localhost:5183`；test → `https://www-test.example.com`；production → `https://www.example.com` |

## nginx 配置示例

前置假设：

- 生产后端为 systemd 托管的 release 二进制，监听 `127.0.0.1:10001`（见 `deploy/production/rust-web-template.service`）；
- 测试环境后端监听 `127.0.0.1:10002`，装在 `/opt/rust-web-template-test`，配置用 `application-test.yaml`
  （落位后为 `server/resources/application.yaml`）指向测试库/测试 Redis/测试 Bucket，两套可同机共存；
- 前端产物按域名放 `/var/www/<域名>/`（root 属主，目录 755、文件 644），与应用目录 `/opt/rust-web-template` 无关；
- API 域名使用独立站点与证书，页面站点不反代 `/app` 与 `/admin`。

### 配置文件放哪里

站点配置写在 `/etc/nginx/sites-available/`，用软链启用到 `/etc/nginx/sites-enabled/`（Debian/Ubuntu 布局）：

```bash
sudo vim /etc/nginx/sites-available/www.example.com.conf
sudo ln -s /etc/nginx/sites-available/www.example.com.conf /etc/nginx/sites-enabled/
sudo nginx -t && sudo systemctl reload nginx
```

| 文件（`/etc/nginx/sites-available/`） | 站点 |
|------|------|
| `www.example.com.conf` | 生产前台站 |
| `admin.example.com.conf` | 生产后台 |
| `www-test.example.com.conf` | 测试前台站 |
| `admin-test.example.com.conf` | 测试后台 |

### 静态资源与 SPA 回退

```nginx
# 带内容哈希的构建产物可以长缓存，index.html 必须不缓存，否则前端发版不生效
location /assets/ {
    expires 30d;
    add_header Cache-Control "public, immutable";
}

location = /index.html {
    add_header Cache-Control "no-cache";
}

location / {
    try_files $uri $uri/ /index.html;
}
```

### 生产前台站：www.example.com

```nginx
server {
    listen 80;
    server_name www.example.com;
    return 301 https://$host$request_uri;
}

server {
    listen 443 ssl;
    http2 on;
    server_name www.example.com;

    ssl_certificate     /etc/nginx/certs/example.com.crt;
    ssl_certificate_key /etc/nginx/certs/example.com.key;

    root /var/www/www.example.com;
    index index.html;
    add_header X-Robots-Tag "index, follow" always;

    # 旧首页入口收敛到 /（站内也有一条等价的前端重定向）
    location = /home {
        return 308 https://$host/$is_args$args;
    }

    # 认证短地址收敛到 /auth/login
    location = /auth {
        return 308 https://$host/auth/login$is_args$args;
    }

    location /assets/ {
        expires 30d;
        add_header Cache-Control "public, immutable";
    }

    location = /index.html {
        add_header Cache-Control "no-cache";
    }

    location / {
        try_files $uri $uri/ /index.html;
    }
}
```

> 发布脚本：`scripts/deploy-web.sh`（默认写入 `/var/www/www.example.com`），服务器地址取 `SITE_HOST`，
> 可用 `SITE_ROOT` 覆盖目标目录；与本节 `root` 必须一致。

### 生产后台：admin.example.com

```nginx
server {
    listen 443 ssl;
    http2 on;
    server_name admin.example.com;

    ssl_certificate     /etc/nginx/certs/www.example.com.crt;
    ssl_certificate_key /etc/nginx/certs/www.example.com.key;

    root /var/www/admin.example.com;
    index index.html;

    # 后台不需要 SEO，也不应被搜索引擎抓取
    add_header X-Robots-Tag "noindex, nofollow" always;

    # 建议再加一层访问控制（Basic Auth 或 IP 白名单）
    # auth_basic "rust-web-template admin";
    # auth_basic_user_file /etc/nginx/htpasswd/rust-web-template-admin;

    location = /robots.txt {
        add_header Content-Type text/plain;
        return 200 "User-agent: *\nDisallow: /\n";
    }

    location /assets/ {
        expires 30d;
        add_header Cache-Control "public, immutable";
    }

    location = /index.html {
        add_header Cache-Control "no-cache";
    }

    location / {
        try_files $uri $uri/ /index.html;
    }
}
```

> 发布脚本：`scripts/deploy-admin.sh`（默认写入 `/var/www/admin.example.com`）。

### 测试前台站：www-test.example.com

相比生产多了三件事：Basic Auth 挡人、`X-Robots-Tag` 与 `robots.txt` 挡爬虫。

```nginx
server {
    listen 443 ssl;
    http2 on;
    server_name www-test.example.com;

    ssl_certificate     /etc/nginx/certs/www.example.com.crt;
    ssl_certificate_key /etc/nginx/certs/www.example.com.key;

    root /var/www/www-test.example.com;
    index index.html;

    auth_basic "rust-web-template test";
    auth_basic_user_file /etc/nginx/htpasswd/rust-web-template-test;
    add_header X-Robots-Tag "noindex, nofollow" always;

    location = /robots.txt {
        add_header Content-Type text/plain;
        return 200 "User-agent: *\nDisallow: /\n";
    }

    location = /home {
        return 308 https://$host/$is_args$args;
    }

    # 认证短地址收敛到 /auth/login
    location = /auth {
        return 308 https://$host/auth/login$is_args$args;
    }

    location /assets/ {
        expires 7d;
        add_header Cache-Control "public";
    }

    location = /index.html {
        add_header Cache-Control "no-cache";
    }

    location / {
        try_files $uri $uri/ /index.html;
    }
}
```

> 测试站点的 Basic Auth 只保护静态页面；API 域名不使用 Basic Auth。业务上线后的**免登录公开页**
> 仍会要求输入密码，如需放行，可对个别路径单独 `auth_basic off`（不推荐对整站关闭）。

### 测试后台：admin-test.example.com

与测试前台站相同，只改 `server_name` 与 `root`，并建议额外启用 Basic Auth：

```nginx
server {
    listen 443 ssl;
    http2 on;
    server_name admin-test.example.com;

    ssl_certificate     /etc/nginx/certs/www-test.example.com.crt;
    ssl_certificate_key /etc/nginx/certs/www-test.example.com.key;

    root /var/www/admin-test.example.com;
    index index.html;

    auth_basic "rust-web-template admin test";
    auth_basic_user_file /etc/nginx/htpasswd/rust-web-template-admin-test;
    add_header X-Robots-Tag "noindex, nofollow" always;

    location = /robots.txt {
        add_header Content-Type text/plain;
        return 200 "User-agent: *\nDisallow: /\n";
    }

    location /assets/ {
        expires 7d;
        add_header Cache-Control "public";
    }

    location = /index.html {
        add_header Cache-Control "no-cache";
    }

    location / {
        try_files $uri $uri/ /index.html;
    }
}
```

`htpasswd` 生成方式（第一次执行会创建文件）：

```bash
sudo htpasswd -c /etc/nginx/htpasswd/rust-web-template-test tester
sudo htpasswd -c /etc/nginx/htpasswd/rust-web-template-admin-test admin
```

## 证书与备案

- 通配符只匹配一级：站点域名全部收敛为主域下的单级子域（生产 `www` / `admin` / `api` / `resource`，
  测试一律加 `-test` 后缀，如 `www-test`、`admin-test`），一张 `*.example.com` 泛域名证书即可覆盖，
  用 DNS-01 方式签发（acme.sh 有阿里云 DNS 插件）即可自动续期。
- 中国大陆服务器与 OSS 自定义域名都要求域名已备案；只用阿里云默认 OSS 域名做直链时，可省掉直链域名备案。
- 换证书后记得 `nginx -t && systemctl reload nginx`。

## 上线前检查

| 检查项 | 期望 |
|--------|------|
| 六个页面/API 域名都能打开且证书有效 | `https` 无告警，`http` 301 到 `https`（含两个 API 域名） |
| 主域首页 | `https://www.example.com/` 渲染官网首页，`/home` 308 到 `/` |
| 主域工作台 | 未登录访问 `/dashboard` 跳 `/auth/login?redirect=...`；登录后回跳正确 |
| 主域不再有后台 | `/dashboard`、`/business/*`、`/system/*` 不再出现管理后台界面；主域不加载后台构建 |
| 后台根路径 | 登录 `https://admin.example.com/login` 后进入 `/` 概览看板；`/dashboard` 进 404 |
| 后台返回官网 | 用户菜单「返回官网」整页跳到 `VITE_WEB_BASE_URL` |
| API 预检 | 允许来源返回正确的 `Access-Control-Allow-Origin`、方法和请求头；生产只允许 `www.` 与 `admin.` 两个主域 |
| API 未登录接口 | `/app/v1/auth/user-info` 返回 JSON 401，且带 CORS 头 |
| 测试 API 访问控制 | 不使用 Basic Auth；Bearer 登录不被 nginx 401 拦截 |
| 测试环境 `robots.txt` | 返回 `Disallow: /`，且响应头含 `X-Robots-Tag: noindex` |
| 后台 `robots.txt` | 返回 `Disallow: /`，且页面含 `noindex, nofollow` |
| 测试环境直接访问未带凭据 | 返回 401，要求输入 Basic Auth |
| 测试环境文件存储 | 上传后确认出现在**测试 Bucket**，不在生产 Bucket |
| 测试环境登录 | 用测试库的账号可登录；生产账号在测试环境不存在 |
