# 环境变量与配置

配置以 YAML 文件提供默认值，运行时由 `APP__*` 环境变量覆盖；环境变量优先级最高。
生产与测试的发布包只读取落位后的 `server/resources/application.yaml`，本机 debug 构建读取
`application-dev.yaml`。

## 命名规则

- 环境变量统一使用 `APP_` 前缀；
- 配置层级用双下划线分隔：`APP__SERVER__PORT` 对应 `server.port`；
- 多实例 S3 等由专用解析器读取的配置使用单下划线，例如 `APP_S3_INSTANCES_0_BUCKET`。

## 常用配置

### 服务与数据库

```bash
APP__SERVER__HOST=0.0.0.0
APP__SERVER__PORT=10001

APP__ROOT_DATABASE__URL=postgres://root:pass@localhost:5432/rust_web_template
APP__CUSTOMER_DATABASE__URL=postgres://customer:pass@localhost:6432/rust_web_template
APP__ADMIN_DATABASE__URL=postgres://admin:pass@localhost:6432/rust_web_template
APP__GUEST_DATABASE__URL=postgres://guest:pass@localhost:6432/rust_web_template
```

`root` 直连数据库，用于迁移与运维；其余角色通过 PgBouncer 连接。连接串密码必须与
`migration/src/roles.sql` 中的 `v_*_password` 一致，否则发布脚本会中止。角色权限与 RLS 见
[数据库角色设计](../development/engineering/database-roles.md)。

### Redis 与 JWT

```bash
APP__REDIS__URL=redis://:password@localhost:6379/0

APP__JWT__JWT_SECRET=<secret>
APP__JWT__ISSUER=https://api.example.com
APP__JWT__EXPIRE=86400
```

应用只使用单机 Redis 连接；需要集群时由部署侧代理端点承担。

### 站点与跨域

```bash
APP__SITE__WEB_BASE_URL=https://www.example.com
APP__CORS__ALLOWED_ORIGINS__0=https://www.example.com
APP__CORS__ALLOWED_ORIGINS__1=https://admin.example.com
APP__CORS__MAX_AGE_SECONDS=600
```

新增业务配置时按同样的形状加一节：`server/config/src/model/` 建配置结构体，
`application.yaml` 给默认值，这里登记对应的 `APP__*` 变量。模板自带的事务性通道只有 SMTP 邮件
（短信通道留了 `verification.sms_config` 的接线，按需启用），不带支付等其它第三方配置。

### OSS 与 CDN

```bash
APP__S3__REGION=cn-hangzhou
APP__S3__ACCESS_KEY_ID=<key>
APP__S3__SECRET_ACCESS_KEY=<secret>
APP__S3__ENDPOINT=https://oss-cn-hangzhou.aliyuncs.com
APP__S3__BUCKET=rust-web-template-hz

# 下载按北京时间分时选择 CDN/OSS；鉴权参数要与 CDN 控制台一致
APP__S3__CDN_ENDPOINT=https://resource.example.com
APP__S3__CDN_AUTH__AUTH_TYPE=a
APP__S3__CDN_AUTH__KEY=<cdn-auth-key>
APP__S3__CDN_AUTH__URL_EXPIRE_SECONDS=60
```

上传分片直连 OSS；下载默认签发 CDN 鉴权 URL，北京时间 00:00-07:00 时
改签 OSS 预签名 URL。`cdn_endpoint` 或 `cdn_auth` 缺失、无效时服务拒绝启动。
具体对象路径与回收流程见 [OSS 上传](../development/engineering/oss-upload.md)，下载链路配置见
[OSS 下载：CDN 鉴权与闲时直下](./oss-cdn.md)。

### 注册与 API 访问

```bash
# 为空表示不限制邮箱后缀；配置后按域名匹配（忽略大小写，包含子域）
APP__REGISTRATION__EMAIL_SUFFIX_WHITELIST__0=qq.com

# 后台签发 API Secret 的主密钥：Base64 编码的 32 字节随机值
APP__API_ACCESS__ENCRYPTION_KEY=<base64-key>
```

API 访问主密钥缺失、解码失败或长度不对时服务启动失败。轮换主密钥必须离线重新加密全部存量 Secret，
不能在运行中直接替换。

## 注入方式

生产与测试由 systemd 注入：非敏感项写在单元的 `Environment=`，敏感项放在单独的
`EnvironmentFile=`（建议 `chmod 600`）。依赖由 Docker Compose 常驻，端口只绑定 `127.0.0.1`。

```ini
[Service]
Environment=APP__SERVER__PORT=10001
EnvironmentFile=-/etc/rust-web-template.env
```

测试环境使用 `rust-web-template-test.service` 与 `/etc/rust-web-template-test.env`，端口 `10002`。
环境由落位脚本选择配置文件，不依赖环境变量切换。

本机开发直接在 shell 中 `export`；应用不会自动读取 `.env`。

```bash
export APP__ROOT_DATABASE__URL=postgres://root:pass@localhost:5432/rust_web_template
export APP__SERVER__PORT=9528
export APP__JWT__JWT_SECRET=dev-secret-key
export APP__REDIS__URL=redis://localhost:6379/0
```

## 排查

- 环境变量未生效：确认使用 `APP_` 前缀、层级分隔符与配置键完全一致；
- 启动失败：检查必填连接串、CDN 鉴权与 API 访问主密钥；
- 类型错误：数字使用纯数字，布尔值使用 `true` / `false`，URL 必须带协议；
- 可用 `env | grep APP_` 核对注入结果，并查看启动日志中的配置加载错误。
