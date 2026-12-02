# OSS 下载：CDN 鉴权与闲时直下

真实对象的下载地址由后端签发。默认走 **CDN 加速域名 + CDN URL 鉴权**：

```text
https://resource.example.com/tmp/uploads/<key>?auth_key=<ts>-<rand>-0-<md5>
```

北京时间 **00:00-07:00** 签发时使用 **OSS 预签名直下**（闲时流量 0.25 元/GB）；
07:00-08:00 虽然仍在闲时，但预留 1 小时给实际下载时长，改走 CDN；
08:00 之后也走 CDN（约 0.39 元/GB），避免 OSS 峰值流量 0.5 元/GB。
客户端直连 CDN 或 OSS，后端不参与传输；上传分片始终直连 OSS。`s3.cdn_endpoint` 与
`s3.cdn_auth` 仍是必填项，缺失或无效会让服务启动失败；闲时直下是显式路由，不是配置缺失后的回退。
编辑器用的 `template-assets/` 模板素材任何时段都走 OSS 预签名，见下文。

大文件不经过 API 进程：上传直连 OSS，下载走下面的 CDN 或 OSS 直下链路。

| 环境 | 加速域名 | 源站 Bucket | 回源 Host | 代码里的配置 |
|------|----------|-------------|-----------|--------------|
| 生产 | `resource.example.com` | `rust-web-template-hz`（杭州） | `rust-web-template-hz.oss-cn-hangzhou.aliyuncs.com` | `application.yaml` → `s3` |
| 测试 | `resource-test.example.com` | `rust-web-template-test`（杭州） | `rust-web-template-test.oss-cn-hangzhou.aliyuncs.com` | `application-test.yaml` → `s3` |
| 本机 | `resource-test.example.com` | `rust-web-template-test`（杭州，与测试共用） | `rust-web-template-test.oss-cn-hangzhou.aliyuncs.com` | `application-dev.yaml` 复用测试 CDN 配置 |

## 成本口径

CDN 链路的成本拆成下面四项：

| 项 | 单价 | 说明 |
|---|---|---|
| CDN 边缘节点下载费 | 0.24 元/GB | 按 CDN 发给客户端的流量计 |
| CDN 回源流量费 | 0.15 元/GB | 缓存未命中时按回源量计；命中缓存则为 0 |
| 存储 | 0.0001666667 元/GB·小时 | ≈0.12 元/GB·月（≈0.004 元/GB·天） |
| 请求费 | 0.01 元/万次 | 摊到单次下载可忽略 |

**下载类签名默认「每位下载者只放行一次」**，意味着同一份文件基本每次都是缓存未命中，CDN 单位成本按
0.24 + 0.15 = **0.39 元/GB** 估算；只有被重复下载并命中缓存时才只花边缘的 0.24 元/GB。
OSS 直下则分时计价：北京时间 00:00-08:00 为 **0.25 元/GB**，其余时段 **0.5 元/GB**。
因此闲时直下比 CDN 便宜，峰值时段仍必须走 CDN。阿里云价格随时调整，接入前以控制台报价为准。
三套配置都配了 `cdn_endpoint` 与 `cdn_auth`：生产用 `resource`，测试与本机开发用 `resource-test`。
本机复用测试 Bucket，因此 CDN 域名和 `cdn_auth` 也必须与 `application-test.yaml` 保持一致。

## 为什么用 CDN 鉴权

1. **能吃到 CDN 缓存。** 官方文档明确：URL 鉴权通过后，CDN 会「去掉 URL 中与鉴权相关的部分参数，
   还原为原始 URL」，再生成缓存 key 并发起回源——所以同一份文件**重新签发**（换时间戳、换签名）
   命中的仍是同一份缓存，回源只在第一次发生。
   如果用 OSS 预签名 URL，`X-Amz-*` 是普通查询参数：`过滤参数` 关闭时它们参与缓存键，
   每次预签名都不同 → 每次都是 MISS，缓存命中率≈0，还会失去 CDN 的成本优势。
2. **回源不再依赖 OSS 签名。** URL 里没有 OSS 凭据，泄露出去的只是「1 分钟内可下载这一份文件」的短票据。
3. **代价**：CDN 要能读私有 Bucket（回源鉴权 + RAM 授权），且**有效期改由 CDN 控制台控制**。

闲时直下是单独的成本取舍：放弃 CDN 缓存，换取更低的闲时流量单价。判断依据是**下载开始时刻**，
不是 URL 有效期；只有签发时间在 07:00 前才会直下，给下载留出 1 小时在免峰时段完成的余量。

## 有效期：配在哪里

- 下载 URL 有效期来自 `s3.cdn_auth.url_expire_seconds`
  （`server/resources/application.yaml`，环境变量
  `APP__S3__CDN_AUTH__URL_EXPIRE_SECONDS`）。
- 鉴权串里**只有生成时间**，没有过期时间；过期时间 = 生成时间 + CDN 控制台的
  **「鉴权URL有效时长」**。所以必须在 CDN 控制台把它设成与
  `s3.cdn_auth.url_expire_seconds` 相同的值，否则两边不一致：
  设大了链接超过配置时长仍能下载，设小了正常下载也会 403。

后端签发的 URL 只覆盖「点下载 → 浏览器发出请求」这一步，默认压到 1 分钟是为了让被转发的链接
很快失效。副作用（可接受）：下载按钮点击后停留超过配置时长再重试会 403，重新点一次即可
（会再扣一次下载次数）。

## 长时效展示对象：始终 OSS 预签名

需要长时间展示的小对象（对象键以 `template-assets/` 开头，例如页面皮肤素材）会被多次、
跨会话读取，不能使用下载用的短时 CDN 鉴权 URL。它们改为 **OSS 直接预签名 URL**（24 小时），不走 CDN：
CDN 鉴权对整站生效，绕过 `auth_key` 只换域名只会被 CDN 以
`denied by req auth: no url arg auth_key` 拒绝。前台页面与后台预览里的素材 URL
都遵循同一规则。

这类对象不参与按时间路由，任何时段都走 OSS；业务文件只在闲时窗口内直下，其余时段走 CDN。

## 涉及哪些阿里云产品

| 控制台 | 地址 | 这里要做什么 |
|--------|------|--------------|
| 内容分发网络 CDN | <https://cdn.console.aliyun.com> | 加速域名、回源 Host、**回源鉴权**、**URL 鉴权**、缓存、证书 |
| 对象存储 OSS | <https://oss.console.aliyun.com> | Bucket 权限、防盗链 |
| 访问控制 RAM | <https://ram.console.aliyun.com> | 给 CDN 服务角色授予读对象的权限 |
| 云解析 DNS | <https://dns.console.aliyun.com> | 加速域名的 CNAME |

## 一、RAM：先给 CDN 服务角色开权限

CDN 回源读私有 Bucket 用的不是我们要填的 `auth_key`，而是 CDN 自己的服务角色，
**这一步必须最先做**，否则后面打开回源鉴权只会得到 403。

1. 打开 <https://ram.console.aliyun.com> → 左侧「角色」。
2. 找 `AliyunCDNAccessingOSSRole`（阿里云 CDN 的默认服务角色；没有就点「创建角色 → 云服务角色 →
   选择「CDN」→ 创建」并勾选它）。
3. 「添加权限」→ 选 `AliyunCDNAccessingOSSPolicy`（CDN 读写 OSS 的系统策略）。
   若只想给这两个 Bucket，改为自定义策略，效果等价且更小：

   ```json
   {
       "Version": "1",
       "Statement": [
           {
               "Effect": "Allow",
               "Action": ["oss:GetObject"],
               "Resource": [
                   "acs:oss:*:*:rust-web-template-hz/*",
                   "acs:oss:*:*:rust-web-template-test/*"
               ]
           }
       ]
   }
   ```

   下载只需要 `oss:GetObject`（Range 断点续传同样走 `GetObject`），不需要 List。

## 二、CDN 控制台（生产 / 测试两个域名各做一遍）

打开 <https://cdn.console.aliyun.com> → 左侧「域名管理」→ 点对应域名的「管理」。

1. **基本信息**：业务类型 `大文件下载`；加速区域按需（`中国内地`）；源站类型 `OSS 域名`，
   地址选对应 Bucket（生产 `rust-web-template-hz`、测试 `rust-web-template-test`），端口 `443`。
2. **回源配置**：
   - `回源协议`：HTTPS（或协议跟随）。
   - `回源 HOST`：**必须**是 Bucket 的 OSS 域名，即 `<bucket>.oss-cn-<region>.aliyuncs.com`
     （生产 `rust-web-template-hz.oss-cn-hangzhou.aliyuncs.com`、测试 `rust-web-template-test.oss-cn-hangzhou.aliyuncs.com`）。
     千万别填加速域名本身。
   - `OSS 私有 bucket 回源`（回源鉴权）：**打开**。（先做完第一节。）
     验收方法：用无签名的 URL 访问，响应头应带 `x-oss-cdn-auth: success`，且不再是 `403 AccessDenied`。
3. **缓存配置 / 性能优化**：
   - 缓存过期时间（`缓存配置`）：按目录/后缀自行设（例如 `tmp/uploads` 目录 1 天）。命中与否**不受签名影响**（见上）。
   - `忽略参数`（`性能优化` 菜单里；老控制台叫 `过滤参数`，在 `缓存配置` 下）：
     **`忽略参数` = 是 + `保留指定参数` = `response-content-disposition` + `保留回源参数` = 是**。
     - `保留回源参数` = 是：回源仍带原始 query，OSS 才能收到 `response-content-disposition`
       把下载文件名改成原始文件名（= 否 时参数在回源时被丢掉，下载下来的文件名是一串 hash）。
     - `保留指定参数` 必须是 `response-content-disposition`，**不能留空**：
       下载文件名放在响应头里，而响应头是跟着缓存副本存的。留空时缓存键只有路径，
       于是「谁先回源、响应头就按谁来」——我们的存储是按内容去重的（`files/<sha256>`），
       同一个对象本来就会被不同用户用**不同文件名**下载，留空会让后一个人拿到前一个人的文件名。
       填上之后缓存键 = 路径 + 文件名参数，不同文件名各存一份副本、互不串味。
     - 代价：同一个对象被 N 个不同文件名下载，TTL 内会有 N 份缓存副本（同名重复下载仍只一份）。
       若这个放大不可接受，就得改走「文件名进 URL 路径 + CDN 回源改写 + 自定义 Cache Key 归一」的路线
       （缓存键按对象路径归一，文件名只作用于浏览器保存，代价是后端签名 URL 的形态要改）。
     - 官方说明：URL 鉴权优先级高于忽略参数，CDN 先完成鉴权判断再缓存副本；`auth_key` 不在保留名单里，
       所以重新签发不会掉出缓存。
   - ⚠️ 改完 `忽略参数` 后**边缘已有缓存不会自动更新**，必须在控制台执行一次
     `刷新预热 → URL 刷新`（刷新 `/files/*` 或具体 URL），否则旧的缓存副本还会继续被命中。
4. **访问控制 → URL 鉴权**（核心）：
   - 打开 `URL 鉴权` 开关，`鉴权类型` 选 **方式 A**。
   - `主 KEY` 填一个 6~128 位大小写字母/数字的随机串（备 KEY 可留空），
     记下来——它就是代码里 `cdn_auth.key`。
   - `鉴权URL有效时长` 填 **60**（秒；取值范围 1~31536000，默认 1800）。
   - 保存后用页面上的「鉴权 URL 生成工具」验一下：原始 URL 填
     `https://resource-test.example.com/tmp/uploads/<随便一个存在的 key>`，
     类型 A、填上主 KEY、时长 60，生成结果应与后端签发的形状一致
     （`?auth_key=<十进制时间戳>-<32位十六进制>-0-<32位md5>`）。
   - `Referer 防盗链`：可选，白名单填自己的站点域名。
5. **HTTPS 配置**：给两个加速域名挂证书（免费证书可一键申请），建议强制 HTTPS 跳转。

> ⚠️ 不能只关 CDN 的 URL 鉴权：后端仍会签发 `auth_key`，关闭鉴权后 CDN 无法识别并剥离参数，
> 会退化成「全部不命中缓存、全部回源」。当前代码要求 CDN 鉴权配置必填，不存在关闭鉴权后
> 改走 OSS 直下的分支；闲时直下是显式路由，与此无关。

## 三、代码侧配置

```yaml
s3:
    cdn_endpoint: "https://resource.example.com"   # 生产；测试为 resource-test
    cdn_auth:
        auth_type: "a"          # 与控制台选的鉴权类型一致（a/b/c/f）
        key: "<控制台里的主 KEY>"
        url_expire_seconds: 60  # CDN 控制台的「鉴权URL有效时长」必须与它一致
```

- 这些字段都在 `server/resources/application.yaml`（生产）/ `application-test.yaml`（测试），
  也可以在 `/etc/rust-web-template.env` 里用
  `APP__S3__CDN_AUTH__AUTH_TYPE` / `APP__S3__CDN_AUTH__KEY` 覆盖。
- `s3.cdn_auth.url_expire_seconds` 也可以用
  `APP__S3__CDN_AUTH__URL_EXPIRE_SECONDS` 覆盖。
- `cdn_endpoint`、`cdn_auth.auth_type`、`cdn_auth.key`、`cdn_auth.url_expire_seconds` 均为必填；
  缺失、类型不认、KEY 为空或有效期为 0 都会让服务起不来（`OSS 配置错误`），
  不会因为配置缺失而改走 OSS 直下。
- 鉴权类型对应关系见 `server/shared/src/oss/cdn_auth.rs`（A/B/C/F 的公式与官方示例均有单测）。

## 四、云解析 DNS

`example.com` 下应有两条 CNAME（值用 CDN 域名列表里给出的 CNAME）：

- `resource` → CDN 提供的 CNAME
- `resource-test` → CDN 提供的 CNAME

不要把这些记录直接指向 OSS Bucket 域名，否则绕过 CDN（也就没有缓存与防盗链）。

## 五、验收

```bash
# 1) 后端签发的 URL：对象存在时应 200/206，且不带 X-Amz-*
curl -sI "https://resource-test.example.com/tmp/uploads/<key>?auth_key=<签发的串>"

# 2) 同一个对象再点一次下载（重新签发）→ 应命中缓存
curl -sI "https://resource-test.example.com/tmp/uploads/<key>?auth_key=<新签发的串>" | grep -i x-cache
#    期望 X-Cache: HIT，且回源次数不再增长（CDN 控制台「统计分析 → 回源统计」）

# 3) 过期/篡改签名：应 403
curl -s "https://resource-test.example.com/tmp/uploads/<key>?auth_key=1-0-0-xxx" | head -3

# 4) 无鉴权参数但回源鉴权已开：也能取到对象（说明 CDN 有权限读私有 Bucket）
curl -sI "https://resource-test.example.com/tmp/uploads/<key>" | grep -i x-oss-cdn-auth
```

页面侧：在页面里触发一次下载，按当前北京时间判断应该看到哪种 URL：

- 00:00-07:00：请求域名是 OSS Endpoint，URL 带 `X-Amz-Signature`，
  不带 `auth_key`；
- 其余时段：请求域名是 `resource-test.example.com`（生产 `resource`），URL 带 `auth_key`，
  不带 `X-Amz-Signature`。

两种链路下载下来的文件名都应还原成原始文件名（由签名时带的响应头决定）。

## 六、故障对照

| 现象 | 原因 | 处理 |
|------|------|------|
| `403` + `X-Tengine-Error: … invalid md5hash` | 代码里的 `auth_type`/`key` 与控制台不一致 | 核对两边；注意方式 B 的串是 `KEY+时间戳+路径`，方式 C/F 是 `KEY+路径+时间戳` |
| `403` + `X-Tengine-Error: … expired timestamp` | 超过「鉴权URL有效时长」 | 正常；控制台时长要与 `s3.cdn_auth.url_expire_seconds` 一致 |
| `403 AccessDenied`（`… because of bucket acl`）且响应头**没有** `x-oss-cdn-auth: success` | 回源鉴权没开，或 RAM 没给 CDN 服务角色授权 | 按第一、二节处理 |
| `404 NoSuchKey` | 鉴权过了但对象不在（key 写错或已被清理） | 核对 `file_storage.storage_path` |
| 下载下来的文件名是一串 hash | `response-content-disposition` 没送到 OSS | `性能优化 → 忽略参数` 里把 `保留回源参数` 设为 是；改完做一次 URL 刷新 |
| 每次都 `X-Cache: MISS` | 签名参数被当成了缓存键的一部分 | 确认 CDN `URL 鉴权` 是**开启**状态（关闭时无法剥离参数）；方式 F 不支持带参数 URL，改用 A/B/C |
| 走 CDN 比直连还慢 | 首次访问必然回源；后续应命中 | 连续两次下载，第二次看 `X-Cache` |

> 方式 B/C 的鉴权信息在**路径**里（`/{时间戳}/{md5}/FileName`），CDN 也会剥离后再算缓存键；
> 但方式 F 官方不支持带 `?` 参数的 URL，而我们要带 `response-content-disposition`，
> 所以实际只用 A（推荐）或 B/C。
