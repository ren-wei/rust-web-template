# 接口约定

## 路由分组

| 前缀 | 受众 | 鉴权 |
|---|---|---|
| `/app/v1/**` | 前台站、公开页、其他 API 客户端 | JWT；公开路由例外 |
| `/admin/**` | 管理后台 | 后台 JWT + Casbin；公开路由例外 |

路由在 `server/router` 注册，HTTP handler 在 `server/api`，业务逻辑在 `server/service`。`admin` 与 `app` 两类受众保持独立，
跨受众能力只放在 `server/service/src/shared/*_service/`。

## 响应格式

成功与失败都返回统一信封：

```json
{
  "code": 200,
  "data": {},
  "msg": "success",
  "success": true
}
```

| 字段 | 说明 |
|---|---|
| `code` | 业务码；成功为 200 |
| `data` | 成功数据，失败时省略 |
| `extra` | 可选附加数据，例如冲突详情 |
| `msg` | 成功消息或错误说明 |
| `success` | 是否成功 |

错误响应的 HTTP 状态码按业务码映射：`400/401/403/404/500` 保持原值；大于 1000 的业务码统一返回 HTTP 400；
其余返回 500。

## 错误码

错误码按受众与领域分段，由各服务的 `errors.rs` 定义：

| 段 | 领域 |
|---|---|
| `1xxx` | 管理后台与系统域：账号、角色、菜单、域、端点、访问密钥、配置、任务实例、日志 |
| `2xxx` | 前台认证、验证码与账号注销 |
| `3xxx`–`7xxx` | 留给业务域自定义：一个服务占一段，段内连续编号 |

新增错误时复用所属服务的唯一错误枚举 `{Service}Error`，实现 `ApiError` 提供 `code` 与 `message`；
所有 `return Err` 与 `map_err` 构造错误的位置先写 `project_error!`，日志包含业务上下文。

## 分页

后端统一使用 `PageRequest` / `PaginatedData<T>`：

```json
{
  "current": 1,
  "size": 20,
  "total": 42,
  "records": []
}
```

查询参数中的数字通常以字符串传入，由反序列化层解析；前端不要依赖后端接受任意类型。

## 鉴权与授权

### 前台站

- 登录返回 access token 与 refresh token；refresh token 存储在 Redis，刷新时轮换并删除旧值。
- access token 过期返回 401；客户端使用 refresh token 换取新令牌。
- 退出登录把当前 access token 加入黑名单，并删除该用户的 refresh token。
- 公开下载、上传与链接详情不要求登录；需要识别下载者时使用可选 JWT 中间件或 `tempUserUuid`。

### 管理后台

- 后台账号与前台账号隔离，独立登录页与令牌。
- 路由鉴权使用 JWT，接口权限使用 Casbin；菜单、角色与接口权限在后台维护。
- 后台写操作记录操作日志，登录成功与失败记录登录日志。
- 同一 IP 对同一账号 15 分钟内连续失败 5 次后锁定 15 分钟（错误码 `1514`）；同一 IP 下的其他账号不受影响。

### 访问密钥（AccessKey）

- 服务端到服务端调用用 AccessKey 签名：请求带 keyId、nonce、时间戳与签名，中间件按窗口与 nonce 去重。
- 规则与实现见 `server/core/src/sign/`，密钥在后台「访问密钥」页维护，只用于机器对机器接口。

## DTO 与校验

- HTTP 层使用 `XxxRequest` / `XxxQuery`，通过 serde 与 validator 完成解析和基础校验。
- Service 层输入输出统一为 `XxxInput` / `XxxOutput`，方法参数命名为 `input`。
- 可枚举字段使用领域枚举，不用字符串；字符串到枚举的转换放在 API 或适配器边界。
- 纯字段转换实现 `From` 并放在 `output.rs`；涉及 IO 的转换留在 service 或 adapter。

## OpenAPI 与客户端

```bash
make generate-openapi          # 生成 api-doc/openapi.json 与 TypeScript 客户端
cd app && node tool/generate_api.mjs
```

接口注解使用 `#[utoipa::path]`，请求与响应类型实现 `ToSchema`。`api-doc/` 是生成物，不手改。

## 幂等与事务

- 回调、清理、回收、定时任务必须可重复执行；用业务单号、账期、`cleaned_at` 或状态条件保证幂等。
- 配额扣减、名额占用、任务租约使用带条件的原子 SQL；需要跨表一致时放在同一事务。
- OSS 与数据库无法同事务时，先写可恢复的中间状态，再由清理任务补偿。
