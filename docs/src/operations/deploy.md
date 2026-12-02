# 后端部署与发布（手动）

本文只讲**后端**（应用本体）的部署；前台站与后台的构建、发布见
[前端部署与发布](./frontend-deploy.md)，nginx 站点细节见
[域名与多环境约定](./domains.md)。

后端不承载大文件流量——上传由客户端直连 OSS，下载由客户端直连 CDN（CDN 回源到私有 Bucket）
或在北京时间闲时直连 OSS，
服务端只做 URL 签名与元数据操作，因此在途请求在毫秒级排空。配合 socket activation，
重启期间端口始终由 systemd 持有，客户端连得上、只是短暂排队，可以做到无感知发布。

数据库与缓存由 Docker 常驻（production 用仓库根目录的 `compose.yaml`，test 用 `compose-test.yaml`），
应用本体由 systemd 运行。

## 发布方式

**发布全部在本机手动执行**：构建、打包、上传、数据库迁移、`roles.sql`、落位、重启与健康检查
都由仓库内脚本完成，没有自动部署流水线。

| 环境 | 发布方式 | 服务器地址 |
|---|---|---|
| test | `bash deploy.sh test`，或单独执行 `scripts/deploy-backend-test.sh` | `TEST_SITE_HOST` |
| production | `bash deploy.sh prod`，或单独执行 `scripts/deploy-backend.sh` | `SITE_HOST` |

前后端同版一起发用根目录的 `deploy.sh`；只发单个组件时直接调对应脚本（后端
`scripts/deploy-backend{,-test}.sh`、前台站 `scripts/deploy-web{,-test}.sh`、
后台 `scripts/deploy-admin{,-test}.sh`）。发布要求当前提交正好在与 workspace 版本一致的
tag 上（见下文“先打版本”）。

本文其余内容描述 **systemd 落位机制与部署步骤**：

- “分步首次部署”用于首次装机或首次部署；
- “分步日常/应急发布”用于日常发布与应急重试；
- “启动失败排查”与落位脚本的自动回滚用于人工排障。

## 环境：production / test

一个发布包装两套部署件，**落位脚本按自己的文件名选**：`deploy-release.sh` = production、
`deploy-release-test.sh` = test（本机上传时按目标环境改名）。本机也只需按环境换脚本：
`scripts/deploy-backend.sh` 是生产、`scripts/deploy-backend-test.sh` 是指向它的软链（测试）。
两套名字全部错开、可以装在同一台机器上：

| | production（默认） | test |
|---|---|---|
| 应用目录 | `/opt/rust-web-template` | `/opt/rust-web-template-test` |
| 环境变量文件 | `/etc/rust-web-template.env` | `/etc/rust-web-template-test.env` |
| 单元 | `rust-web-template{,-deps}.service`、`rust-web-template.socket` | `rust-web-template-test{,-deps}.service`、`rust-web-template-test.socket` |
| 监听/探测端口 | 10001 | 10002 |
| compose | 仓库根 `compose.yaml`：5432 / 6432 / 6379 | `compose-test.yaml`：15432 / 16432 / 16379 |
| 配置文件 | `server/resources/application.yaml` | `server/resources/application-test.yaml` |

release 二进制固定读 `server/resources/application.yaml`，所以落位脚本把所选环境的那份配置**改名**落成
这个名字，并清掉资源目录里其余的 `application-*.yaml`；测试环境的端口、库、Redis、测试 OSS 账号都写在
`application-test.yaml` 里，**不依赖 `APP__*` 环境变量**。以下 `<前缀>` 指 `rust-web-template` 或
`rust-web-template-test`，三个单元配合使用：

| 单元 | 作用 |
|------|------|
| `<前缀>-deps.service` | `docker compose up -d --wait` 拉起 PostgreSQL + PgBouncer + Redis，等 healthcheck 通过，开机自启 |
| `<前缀>.socket` | systemd 持有端口，重启期间不出现 connection refused |
| `<前缀>.service` | 应用进程，`Requires=`/`After=` 依赖上面两个单元 |

部署目录约定（`/opt/rust-web-template`；测试为 `/opt/rust-web-template-test`，内部结构相同）：

```tree
/opt/rust-web-template/
├── rust-web-template-server    # 服务端二进制（交叉编译的 Linux 静态产物，见「首次部署」）
├── rust-web-template-migrate   # 数据库迁移工具，重启前执行 `up`
├── server/resources/         # application.yaml、ip2region.xdb、rbac_model.conf、email_templates/、download_templates/、upload_templates/
├── compose.yaml              # 环境依赖编排（与仓库根目录一致）
└── .staging/                 # 发布时解包用（见首次部署第 5 步）
```

> `resources/` 必须与二进制一起发布，应用在运行时按相对路径读取这些文件；目录名 `server/resources`
> 是代码里写死的前缀（见 `server/bin/src/main.rs`、`server/service/src/notification/email_service.rs`），
> 不要改这个目录名。

## 手动部署

### 一键部署（已有环境）

后端 + 前台站 + 后台同版一起发时，可用仓库根目录的 `deploy.sh`。它会按环境选好各步骤的脚本名、
每步打印一句说明，任一步失败立即中止。单独发布组件不经过这个脚本：

```bash
bash deploy.sh test   # 打包 → 后端（test）→ 前台站（test）→ 后台（test）
bash deploy.sh prod   # 打包 → 后端（prod）→ 前台站（prod）→ 后台（prod）
```

一键部署面向已经完成首次装机和环境配置的机器。首次装机、需要改单元/配置、或只想重跑某一步时，使用后面的分步部署。

执行前必须满足以下依赖：

| 类别 | 依赖 |
|---|---|
| 本机构建 | Bash、Git、Rust 1.98.1、目标平台的 musl 交叉工具链、Node.js 与 pnpm；`web/`、`admin/` 已执行 `pnpm install` |
| 本机工具 | `ssh`、`scp`、`tar`、`curl` |
| 版本状态 | 工作区干净且当前提交在 tag 上；生产 tag 必须等于 `v<workspace version>`。测试手动免 tag 时设置 `ALLOW_UNTAGGED=1` 与 `EXPECTED_COMMIT=<sha>` |
| 服务器地址 | 生产 `SITE_HOST`，测试 `TEST_SITE_HOST`，格式为 `user@host` |
| SSH / 权限 | 能免交互登录目标机，并具备远端 `sudo` 权限 |
| 目标机状态 | 已完成首次部署：应用目录、systemd 单元、Compose、环境变量文件、nginx 根目录，以及数据库、Redis、OSS 配置均已就绪 |
| 目标机工具 | `sudo`、systemd、Docker Compose、`curl`、`tar` |

一键部署不会安装这些依赖，也不会初始化新服务器；缺依赖时会在对应步骤直接失败。

### 分步首次部署

1. **本机**（仓库根目录）构建并打包：

```bash
bash scripts/release-pack.sh
```

（脚本要求当前提交正好在某个 tag 上、且工作区干净，不满足会拒绝打包，见「分步日常/应急发布」的版本递增说明。）

打包机必须**交叉编译出 Linux 产物**：发布包跑在服务器上，直接 `cargo build`（macOS）得到的是
Mach-O，服务器只会报 `Exec format error`。脚本默认交叉编译到 `x86_64-unknown-linux-musl`
（全静态，不依赖目标机的 glibc / libssl），服务器是 arm64 就用 `TARGET` 换目标；打包前会校验
两个二进制都是目标平台的 ELF，不一致直接中止：

```bash
brew tap messense/macos-cross-toolchains                       # macOS：预构建 musl 工具链 tap
brew install x86_64-unknown-linux-musl                         # 提供 *-linux-musl-gcc / -ar / -ranlib
# Debian/Ubuntu：sudo apt install musl-tools                     # 只有 *-linux-musl-gcc 包装器，
#                                                                ar / ranlib 自动回退到宿主同名工具
rustup target add x86_64-unknown-linux-musl                    # 缺失时脚本会自动执行
TARGET=aarch64-unknown-linux-musl bash scripts/release-pack.sh # 服务器是 arm64 时
```

脚本用同一 release profile 构建服务端与迁移工具，按线上布局组装两个二进制与
`server/resources/`，再收入两套部署件（`production/`、`test/` 各 3 个单元 + `compose.yaml`）与
`roles.sql`，打成默认输出
`rust-web-template-release.tgz`（可用第一个参数改路径）。

2. **本机** 上传（发布包与落位脚本，包是第 1 步打好的，测试环境与生产环境共用同一个）。
   生产用 `deploy-backend.sh`、测试用 `deploy-backend-test.sh`，地址走环境变量（`export` 一次，
   写进 `~/.zshrc` 后命令行就不用再带前缀）：

```bash
export SITE_HOST=<生产 user@host>                  # 生产地址
export TEST_SITE_HOST=<测试 user@host>             # 测试地址
bash scripts/deploy-backend.sh --no-run            # 只上传到 /tmp，落位留给第 5、6 步
# 测试环境换成：bash scripts/deploy-backend-test.sh --no-run
```

   `deploy-backend.sh` 不负责打包（缺包会提示先跑 `release-pack.sh`），默认在上传后还会执行落位脚本；
   它按**自己的文件名**决定环境（`deploy-backend-test.sh` 是指向它的软链）：生产读 `SITE_HOST`、
   上传成 `deploy-release.sh`，测试读 `TEST_SITE_HOST`、上传成 `deploy-release-test.sh`。
   `--no-run` 只上传，`--file`/`--staging` 改路径，`--` 之后的参数原样透传给远端落位脚本；
   完整用法见 `--help`。

3. **服务器** 配置环境变量（覆盖 `application.yaml` 里的示例凭据；下一步的迁移会读
   `APP__ROOT_DATABASE__URL`。测试环境改写成 `/etc/rust-web-template-test.env`，库里/Redis 连接串已由
   `application-test.yaml` 提供——迁移串的兜底也读它——通常只需配 JWT、SMTP 这些密钥）：

```bash
# `>` 是当前 shell 做的、sudo 只提权 echo：`sudo echo "..." > /etc/xxx.env` 会用普通用户身份打开文件而失败。
# 所以套一层 sudo sh -c '...'（重定向也在 root 下执行）；也可以写成 echo "..." | sudo tee 文件、追加用 sudo tee -a
sudo sh -c 'echo "APP__JWT__JWT_SECRET=<生产密钥>" > /etc/rust-web-template.env'
sudo sh -c 'echo "APP__ROOT_DATABASE__URL=postgres://root:<密码>@localhost:5432/rust_web_template" >> /etc/rust-web-template.env'
sudo sh -c 'echo "APP__ADMIN_DATABASE__URL=postgres://admin:<密码>@localhost:6432/rust_web_template" >> /etc/rust-web-template.env'
sudo sh -c 'echo "APP__CUSTOMER_DATABASE__URL=postgres://customer:<密码>@localhost:6432/rust_web_template" >> /etc/rust-web-template.env'
sudo sh -c 'echo "APP__GUEST_DATABASE__URL=postgres://guest:<密码>@localhost:6432/rust_web_template" >> /etc/rust-web-template.env'
sudo sh -c 'echo "APP__REDIS__URL=redis://:<密码>@localhost:6379/10" >> /etc/rust-web-template.env'
sudo sh -c 'echo "APP__VERIFICATION__SMTP_CONFIG__PASSWORD=<邮箱授权码>" >> /etc/rust-web-template.env'
sudo chmod 600 /etc/rust-web-template.env
```

单元文件已带 `EnvironmentFile=-/etc/rust-web-template.env`，服务每次启动都会读取；
`admin`/`customer`/`guest` 的密码要和 `migration/src/roles.sql` 里的 `v_*_password` 保持一致
（第 6 步的脚本会逐条校验，不一致直接中止）；
`root` 与 Redis 的密码分别由 `compose.yaml` 的 `POSTGRES_PASSWORD`、`redis-server --requirepass` 决定，
要改就两处一起改。

4. **服务器** 创建运行账户（单元里写的是 `User=rust-web-template`，账户不存在时 systemd 会直接以
   `status=217/USER` 启动失败，且 `Restart=always` 会每 2 秒重试刷日志）：

```bash
sudo useradd --system --no-create-home --shell /usr/sbin/nologin rust-web-template
getent passwd rust-web-template      # 有输出即创建成功
```

   运行期应用只用这个身份读 `/opt/rust-web-template`（不需要写权限），所以目录保持 root 属主即可，
   不用 `chown`；`getent` 查得到之后就不必再动它，日常发布不会重建账户。

5. **服务器** 先落位单元与 `compose.yaml`，再拉起环境依赖与监听端口（迁移要有库可连）：

```bash
# 单元文件与 compose.yaml 都由 deploy-release.sh 安装，所以先跑一遍落位；
# 此时数据库还没起来，用 --skip-migrate --skip-roles 跳过迁移与角色同步（第 6 步补上）
sudo bash /tmp/deploy-release.sh --skip-migrate --skip-roles --no-restart /tmp/rust-web-template-release.tgz

sudo systemctl enable --now rust-web-template-deps.service   # PostgreSQL + PgBouncer + Redis，等 healthcheck 通过
sudo systemctl enable --now rust-web-template.socket         # 端口开始监听，此后不再关闭
```

   测试环境把 `deploy-backend.sh` 换成 `deploy-backend-test.sh`（同一个文件的软链，远端脚本随之叫
   `deploy-release-test.sh`），单元名换成 `rust-web-template-test-deps.service` /
   `rust-web-template-test.socket`，应用目录与环境文件也换成 `-test` 版本；手工调用落位脚本时用
   `deploy-release-test.sh` 这个名字。

   这一步只装单元、`compose.yaml` 与二进制，不碰数据库；依赖容器起不来时看
   `journalctl -u rust-web-template-deps`。

   落位结果逐条核对（`diff` 无输出、`is-enabled` 为 `enabled`、`show` 能打印路径、`ss` 能看到端口）：

```bash
pkg=/tmp/rust-web-template-release.tgz
for f in /etc/systemd/system/rust-web-template-deps.service \
         /etc/systemd/system/rust-web-template.socket \
         /etc/systemd/system/rust-web-template.service \
         /opt/rust-web-template/compose.yaml; do
    diff <(tar -xOf "$pkg" "./$(basename "$f")") "$f" && echo "一致 $f"
done

sudo systemctl daemon-reload                 # 不 reload 的话 systemd 还不认识新单元
systemctl is-enabled rust-web-template-deps.service rust-web-template.socket
systemctl show -p FragmentPath --value rust-web-template.socket
ss -ltn 'sport = :10001'                     # socket 已开始监听
```

> `systemctl cat <unit>` 读的是磁盘上的单元文件，不需要 `daemon-reload` 就能确认内容；
> 要判断「systemd 已加载、且开机自启」，得看 `systemctl show` 与 `is-enabled`。

6. **服务器** 执行迁移并正式落位（首次部署用 `--no-restart`，此时还没有旧版本要替换）：

```bash
sudo bash /tmp/deploy-release.sh --no-restart /tmp/rust-web-template-release.tgz
```

脚本顺序：检查 `/opt/rust-web-template`、`/etc/systemd/system` 可写 → 解包到 `.staging` →
**执行数据库迁移** → **重跑 `roles.sql`**（幂等、单事务，给迁移新建的表授权、同步 RLS 策略）→
探测旧进程 `/health` 确认迁移兼容 → `mv` 原子替换二进制（`mv` 是 rename，运行中的旧进程继续用旧 inode，
直接覆盖会报 `Text file busy`）→ 同步 resources → 安装单元与 `compose.yaml` → `daemon-reload`，
最后按需重启。首次部署用 `--no-restart`，等下一步手工启动。

7. **服务器** 启动服务：

```bash
sudo systemctl start rust-web-template.service
```

8. **服务器** 验证（测试环境端口是 10002）：

```bash
systemctl status rust-web-template-deps.service rust-web-template.socket rust-web-template.service
curl -fsS http://127.0.0.1:10001/health
```

### 分步日常/应急发布

打包与发布脚本要求当前提交**正好在某个 tag 上、且工作区干净**（发布件要能对上版本）。
测试环境想从不在 tag 上的提交发布，可同时设置 `ALLOW_UNTAGGED=1` 与 `EXPECTED_COMMIT=<sha>`
免掉 tag 要求，但仍绑定具体提交。生产发布始终要求精确 tag。先打版本：
`make version patch`（等价于 `bash scripts/version.sh <major|minor|patch|premajor|preminor|prepatch|prerelease>`）
会把后端 workspace 与前端 pnpm 包的版本一起递增，同步 `Cargo.lock` / `pnpm-lock.yaml`，提交并打 `v<版本>` 标签。

**本机**先打包（第 1 步，测试与生产共用），再按环境选脚本上传并在远端执行第 6 步（迁移、落位、重启）：

```bash
bash scripts/release-pack.sh                       # 打包，两个环境共用这一个包
bash scripts/deploy-backend-test.sh                # 测试环境（地址取 TEST_SITE_HOST）
bash scripts/deploy-backend.sh                     # 生产环境（地址取 SITE_HOST）
bash scripts/deploy-backend.sh -- --skip-migrate   # 透传落位脚本开关
```

   地址只需 `export SITE_HOST=...` / `export TEST_SITE_HOST=...` 一次；服务器侧无需再手工执行。想单独跑落位脚本
   （例如补一次 `sudo bash /tmp/deploy-release.sh /tmp/rust-web-template-release.tgz`）也仍然可以。

落位脚本在重启前把二进制、迁移工具、`server/resources`、systemd 单元与 `compose.yaml` 备份到
`<APP_DIR>/.rollback`；重启后轮询本机 `/health` 30 秒，失败时自动恢复备份并重启旧版本。成功时删除
`.rollback`，`--no-restart` 时保留供手工回退。回滚只恢复运行时文件：`compose.yaml` 会还原成旧文件，
但不会重建已经在运行的容器；首次部署没有旧二进制，不会自动回滚，脚本会报错并保留现场。健康检查依赖
`curl`，服务器缺失时落位脚本会在动手前直接中止，不会把校验当成通过。数据库迁移不自动执行 `down`，
回滚依赖 expand/contract 兼容性。

要透传开关（`--skip-migrate` / `--skip-roles` / `--no-restart` / `--skip-build`）或只跑其中一步，
仍然直接调对应的单独脚本。

远端落位脚本一次完成落位、迁移、`roles.sql`、兼容性校验与重启；常用开关：`--skip-migrate`（跳过迁移）、
`--skip-roles`（跳过 roles.sql）、`--no-restart`（不重启）、
`--force`（跳过密码一致性检查或健康探测失败仍继续）。

## 远程连接数据库（SSH 隧道，可选）

远程访问统一使用连接工具内置的 SSH 隧道（通常标为 `SSH Tunnel` / `隧道`），**不要把 PostgreSQL
绑定到 `0.0.0.0`**，也不要为数据库开放安全组端口。SSH 负责链路加密，数据库端口仍只在服务器回环监听。

### DBX 示例

新建 PostgreSQL 连接，在“连接信息”页填写数据库信息：

| 配置项 | production | test |
|---|---|---|
| 主机 | `127.0.0.1` | `127.0.0.1` |
| 端口 | `5432` | `15432` |
| 用户名 | `root` | `root` |
| 数据库 | `rust_web_template` | `rust_web_template` |
| 密码 | `compose.yaml` 中的 `POSTGRES_PASSWORD` | `compose-test.yaml` 中的 `POSTGRES_PASSWORD` |

然后在“隧道/代理”中添加一层 SSH：

| 配置项 | 填写内容 |
|---|---|
| SSH 主机 | 生产 `<host>`，测试 `<test-host>`，只填主机名，不带 `user@` |
| SSH 端口 | 默认 `22`，按服务器实际配置修改 |
| SSH 用户 | 登录服务器的运维账户 |
| 登录方式 | 私钥、密码或 `ssh-agent`，按服务器授权选择 |
| 本地端口 | 留空自动分配；需要给其他本地工具复用时再固定 |
| 允许局域网访问隧道 | 保持关闭 |

保存前先执行“测试 SSH 隧道”，再测试数据库连接。其他数据库客户端同理：数据库地址填 `127.0.0.1`，
在客户端的 SSH 配置中填写服务器地址与登录凭据。

如需使用应用角色连接，可在数据库配置中把端口改为 `6432`（test 为 `16432`），用户名换成
`admin`、`customer` 或 `guest`，SSH 配置不变。`root` 直连只用于迁移和排障；服务器没有为
PostgreSQL 配置 TLS，不要在客户端额外开启 SSL，链路安全由 SSH 隧道提供。

## 迁移与兼容性

- **迁移在重启前执行**：新版服务依赖迁移后的结构，而迁移时旧进程还在服务请求，所以迁移必须**向前兼容**。
- **只做加法**：新增表、可空列、带默认值的新列、索引（大表用 `CONCURRENTLY`）都安全；不要在同一版里
  重命名或删除旧代码仍在使用的列/表，删除与收紧留到下一版（新代码跑稳、不再需要回滚之后）。
- **每次部署重跑 `roles.sql`**：迁移新建的表需要重新授权（脚本按表逐个 `GRANT`，另配
  `ALTER DEFAULT PRIVILEGES`），RLS 策略也要跟上；脚本只处理 admin/customer/guest，
  对 `root` 零修改。脚本本身幂等（先清后授），部署时以
  `psql -1 -v ON_ERROR_STOP=1` 单事务执行，失败会整体回滚，不会留下“授权被回收”的中间状态。
  执行前会校验 `roles.sql` 里 `admin/customer/guest` 的密码与 `/etc/rust-web-template.env`
  （或 `application.yaml`）的连接串一致——不一致说明两边漂移了，重跑会把线上角色密码改回文件里的值，
  脚本会直接中止（确认要以文件为准时加 `--force`）。
- **兼容性校验**：迁移后脚本会探测旧进程 `/health`（production 10001、test 10002）；迁移失败或探测失败时脚本直接退出，
  此时二进制、单元、`compose.yaml` 都还没被替换，旧版本继续跑，排查后可重跑（确认无误再加 `--force`）。
- **手动执行迁移与角色同步**（脚本里也是这两个命令；`DATABASE_URL` 取 root 直连串，不走 PgBouncer，
  `roles.sql` 直接在容器内用容器里的 psql 执行）：

```bash
sudo DATABASE_URL='postgres://root:<密码>@localhost:5432/rust_web_template' /opt/rust-web-template/rust-web-template-migrate up
sudo docker exec -i rust-web-template-postgres \
  psql -U root -d rust_web_template -1 -v ON_ERROR_STOP=1 < /opt/rust-web-template/.staging/roles.sql
```

（测试环境：二进制在 `/opt/rust-web-template-test/`，容器是 `rust-web-template-test-postgres`，
root 直连端口 `15432`。）

- **回滚**：结构只做了加法，把上一版二进制换回去（重走第 6 步 + 重启）即可，数据库不需要回滚。
## 注意事项

- 端口以 `<前缀>.socket` 的 `ListenStream` 为准（10001 / 10002），需与落位后的 `application.yaml` 的
  `server.port` 一致；socket activation 下服务不再按配置 bind 地址（**服务器**）。
- 改环境变量文件（production `/etc/rust-web-template.env`、test `/etc/rust-web-template-test.env`）后
  `sudo systemctl restart <前缀>.service` 即生效，
  不需要 `daemon-reload`（`EnvironmentFile` 是每次启动读取的）；改单元文件本身才需要（**服务器**）。
- 依赖顺序由 systemd 保证：deps 单元的 `--wait` 会等所有 healthcheck 通过才返回（**服务器**）；
  若应用先起来，`server/initialize` 连不上库会记录错误并以非零码退出，`Restart=always` 每 2 秒重试，
  依赖恢复后自动启动成功，不会再带病运行到请求阶段才暴露。
- 依赖容器的数据在 named volume 中，`systemctl stop` 不会清空；只有 `docker compose down -v` 才会删除（**服务器**）。
- 依赖端口默认只监听回环；远程访问见「远程连接数据库（SSH 隧道，可选）」，不要改绑 `0.0.0.0`（**服务器**）。
- 服务单元用 `Type=exec`：应用没有实现 `sd_notify`，写 `Type=notify` 会在
  `TimeoutStartSec` 超时后被判为失败。
- 不要手写 `Environment=LISTEN_FDS=1`：systemd 会自己设置，且应用会校验 `LISTEN_PID`
  是否指向自己。
- 发布包必须**跨机器可跑**：`.cargo/config.toml` 刻意不用 `target-cpu=native`，x86_64 固定
  `x86-64-v2` 基线。本机（AMD）编出的包带上 SSE4a 这类厂商专有指令，在 Intel 服务器上会
  以 `signal=ILL` 启动失败（`journalctl -k` 里是 `trap invalid opcode`）。本机压测要用
  native 请临时覆盖：`RUSTFLAGS="-C target-cpu=native" make build`（只影响本机二进制），
  别把它提交进配置。
- 日志（**服务器**）：`journalctl -u rust-web-template -f`（测试：`-u rust-web-template-test`）。
- 后台「审计 → 系统日志」页读的就是同一份 journal：只读、按 `application.yaml` 的
  `system_log.units` 白名单限定服务单元，超管专用。服务单元靠 `SupplementaryGroups=systemd-journal`
  拿读权限（systemd 降权时设置补充组），**不需要**把 `rust-web-template` 加进 `/etc/group`；
  改动单元文件后要 `daemon-reload` 再 `restart`。
- **本机**验证 socket activation：`systemd-socket-activate -l 10001 ./target/release/rust-web-template-server`。

## 启动失败排查

| 现象 | 原因 | 处理 |
|------|------|------|
| `status=217/USER`、`Failed to determine user credentials` | 系统里没有 `rust-web-template` 账户 | `sudo useradd --system --no-create-home --shell /usr/sbin/nologin rust-web-template` |
| `Unit rust-web-template.socket could not be found` | 单元未落位，或落了但没 `daemon-reload` | 先跑首次部署第 5 步落位，再 `systemctl daemon-reload` |
| `status=200/CHDIR` | `/opt/rust-web-template` 不存在 | 同上，先落位 |
| `status=203/EXEC`、`No such file` | 二进制未落位或不可执行 | 检查 `/opt/rust-web-template/rust-web-template-server`，重跑落位脚本 |
| `cannot execute binary file: Exec format error` | 发布包是构建机（macOS）的原生产物（Mach-O），不是 Linux ELF | 用 `bash scripts/release-pack.sh` 交叉编译后重新打包上传；落位脚本现在会在动数据库之前拦截 |
| `Fail to acquire database connection: Conn(SqlxError(PoolTimedOut))` | 迁移连接串指向的库没在监听（依赖单元没起，比如首次部署漏了第 5 步；或 env 文件里的 `APP__*_DATABASE__URL` 是旧值）。sqlx 连不上、认证失败都只报这一个错 | 先 `sudo systemctl enable --now rust-web-template-test-deps.service`（生产去掉 `-test`），`ss -lnt \| grep 15432` 确认在听，再重跑落位。落位脚本现在会在迁移前先探一次端口并直接报错 |
| `code=killed, signal=ILL`，`journalctl -k` 有 `trap invalid opcode` | 二进制带了服务器 CPU 不支持的指令（跨厂商编包） | 确认构建机 `.cargo/config.toml` 未使用 `target-cpu=native`，重新打包发布 |
| 服务反复 `activating (auto-restart)` | 上面任一原因 + `Restart=always` 的 2 秒重试 | 先 `systemctl stop rust-web-template.service` 止噪，修好再 `start` |

> 测试环境把表中所有 `rust-web-template` 换成 `rust-web-template-test`、`/opt/rust-web-template` 换成
> `/opt/rust-web-template-test`（健康检查端口 10002）。
