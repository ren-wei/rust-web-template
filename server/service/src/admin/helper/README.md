# admin/helper（admin 受众私有共享层）

仅管理后台内部共享的 SQL 与工具。**准入规则**：受众私有的 SQL 留在各服务的
`adapters/`；被 ≥2 个 admin 服务共用、且不属于跨受众能力的，才放这里；
跨受众能力一律上升到 `shared/*_service`。`app` 侧不得导入本目录。

- **形态**：函数形态原语（`csv_helper` / `datetime_helper`）+
  一个端口形态子模块（`user_directory/`）。判定规则见 code-style.md「服务形态」。

## 提供什么

- [`csv_helper.rs`](csv_helper.rs)：CSV 单元格转义与拼装，供各导出接口复用。
- [`datetime_helper.rs`](datetime_helper.rs)：查询参数时间解析
  （`parse_query_datetime`，支持只给日期时补到当天末尾）。
- 新增共享 SQL 时按同样的形状建一个子模块：只放查询/写入函数，不放缓存、HTTP、权限和业务编排，
  统一走 admin 连接；被第二个服务复用之前，先留在它自己的 `adapters/` 里。
- [`user_directory/`](user_directory/mod.rs)：「用户 ID → 可读名称」批量解析
  （`UserDirectoryPort` + `SysUserDirectoryAdapter`），审计字段落库的是用户 ID，
  多个后台服务共用同一套查询与名称口径。

## 关键不变量

- 这里的服务只认 admin 受众：引用方全部在 `admin/` 下，无一处跨受众导入。
- 本目录只放中性数据操作，业务口径由各消费服务自己决定。
