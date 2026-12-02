# 数据库角色

Rust Web Template 使用 PostgreSQL 行级安全（RLS）隔离用户数据，并按访问来源拆分数据库连接。

## 角色

| 角色 | 用途 | 连接 |
|---|---|---|
| `root` | 迁移、实体生成、Casbin 策略与手工运维 | 直连 PostgreSQL，不处理业务请求 |
| `admin` | 管理后台业务读写与系统配置 | 经 PgBouncer |
| `customer` | 用户自身数据读写 | 经 PgBouncer |
| `guest` | 公开链接、匿名访客、临时用户 | 经 PgBouncer |

角色由 `migration/src/roles.sql` 创建并重复执行收敛。脚本只处理 `admin`、`customer`、`guest`：
不创建、修改、删除 `root`，不修改 root 密码，也不向 root 授权。root 的权限来自超级用户与业务对象所有权。

## 权限边界

### root

- 迁移工具、sea-orm-cli 与 Casbin 适配器使用。
- 拥有 DDL、备份恢复与全部数据权限。
- 业务会话不得使用 root 连接。

### admin

- 系统表与业务表读写、后台配置与审计查询。
- 无创建/删除数据库或角色的权限。
- 后台服务统一使用 admin 连接。

### customer

- 只能读写自己的数据：模板自带 `tb_user`（SELECT / INSERT / UPDATE）与 `tb_system_config`（SELECT）。
- 前台侧表通过 RLS 限制到 `user_id`。
- 前台用户自身数据的写操作在 customer 身份的事务中执行。

### guest

- 只读对访客可见的系统配置（`tb_system_config`）。
- 新增免登录可见的业务表时，把只读授权加进 `roles.sql` 的 guest 段，并在这里登记。
- 免鉴权的公开接口使用 guest 连接。

## RLS

模板启用 RLS 的表是 `tb_user`（按 `user_id` 隔离，另含登录与注册用的特殊策略）与
`tb_scheduled_task_record`（只允许 admin 读写）。新增业务表时按同样的形状加策略，
命名遵循 `{table}_{audience}_{action}`。

```mermaid
flowchart TB
    subgraph Requests["请求来源"]
        CustomerReq["登录前台用户"]
        GuestReq["公开链接 / 临时用户"]
        AdminReq["后台请求"]
        OpsReq["迁移 / 运维"]
    end

    subgraph Config["CurrentConfig"]
        CustomerCfg["Customer(user_id)"]
        GuestCfg["GuestLink / GuestTempUser<br/>GuestDownloadTask / GuestUploadTask"]
    end

    subgraph Connections["数据库连接"]
        CustomerConn["customer 连接"]
        GuestConn["guest 连接"]
        AdminConn["admin 连接"]
        RootConn["root 连接"]
    end

    Helper["db_helper::exec_with_current_config"]
    RLS["PostgreSQL RLS<br/>user_id / link_code / temp_user_id"]
    Tables[("业务表")]

    CustomerReq --> CustomerCfg --> Helper --> CustomerConn --> RLS
    GuestReq --> GuestCfg --> Helper --> GuestConn --> RLS
    RLS --> Tables

    AdminReq --> AdminConn -->|"后台策略 / 全量管理"| Tables
    OpsReq --> RootConn -->|"表 owner，RLS 不 FORCE"| Tables
```

应用侧访问受保护表时使用：

```rust
db_helper::exec_with_current_config(db, CurrentConfig::Customer { user_id }, |txn| async move {
    // 在事务中执行查询或写入
})
```

常见身份：

| 配置 | 语义 |
|---|---|
| `CurrentConfig::Customer { user_id }` | 当前登录前台用户 |
| `CurrentConfig::GuestLink { link_code }` | 公开链接访问者 |
| `CurrentConfig::GuestTempUser { temp_user_uuid }` | 匿名访客身份 |
| `CurrentConfig::GuestDownloadTask { link_code, temp_user_id }` | 匿名下载任务 |
| `CurrentConfig::GuestUploadTask { link_code, temp_user_id }` | 匿名上传任务 |

`root` 是表 owner，RLS 只 `ENABLE` 不 `FORCE`，因此 root 不受策略限制；这正是迁移与清理任务可以跨用户操作的原因。
后台请求使用 admin 连接，不需要为每个请求设置前台用户身份。

## PgBouncer

- 应用经 PgBouncer 连接，连接串中的角色密码必须与 `roles.sql` 中的 `v_*_password` 一致。
- PgBouncer 使用 `pgbouncer_auth()` 做密码校验；脚本为它保留 `GRANT EXECUTE`。
- 生产部署在迁移后立即重跑 `roles.sql`，为新表补授权与策略。

## 新增表清单

新增业务表时：

1. 在 schema 迁移中创建表与索引。
2. 在 `roles.sql` 中补充表级授权。
3. 如需租户隔离，启用 RLS 并添加 customer/guest/admin 策略。
4. 若使用新角色或新连接身份，补充 `CurrentConfig` 与初始化配置。
5. 执行 `make sync-roles` 并补集成测试，验证越权访问被拒绝。

角色、授权和 RLS 只由 `roles.sql` 管理，不要写成 schema 或数据迁移。

## 安全要求

- 密码使用强随机值，生产与测试隔离。
- 连接只绑定 `127.0.0.1` 或受控内网；不对公网开放数据库端口。
- 业务日志不打印连接串、密码或令牌。
- 角色变更后审计现有权限，避免残留授权。
