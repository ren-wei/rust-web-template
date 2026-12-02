# sys_menu_service（系统菜单服务）

后台菜单的树形查询、常量路由与编辑，以及角色已分配菜单的查询。

- **形态**：完整服务。判定规则见 code-style.md「服务形态」。

## 提供什么

- [`TMenuService`](service.rs)：服务契约（`Arc<dyn ...>` 注入，测试可 mock）——
  `tree_menu` / `get_menu_list` / `get_constant_routes` / `get_menu` /
  `update_menu` / `get_menu_ids_by_role_id`。
- [`SysMenuRepositoryPort`](ports.rs)：菜单行读写端口，由
  `adapters/sys_menu_repository_adapter.rs` 的 `SysMenuRepositoryAdapter` 实现。
- 输入/输出 DTO 在 `input.rs` / `output.rs`；错误枚举 [`MenuError`](errors.rs)；
  单元测试在 `tests.rs`。

## 关键不变量

- 菜单树只含启用的非固定菜单；常量路由与动态菜单分开供给前端，
  角色到菜单的分配在 `admin::sys_authorization_service`。
