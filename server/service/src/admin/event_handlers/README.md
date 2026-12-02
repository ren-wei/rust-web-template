# event_handlers（后台登录事件处理）

把 `admin/events` 的事件组合成一次登录的落库动作：登录日志 + 访问令牌。

- **形态**：函数形态原语（静态处理器，无端口/适配器）。
  判定规则见 code-style.md「服务形态」。

## 提供什么

- [`AuthEventHandler::handle_login`](auth_event_handler.rs)：接收 `AuthEvent`
  （登录结果、令牌、IP、UA 等），写登录日志；仅登录成功时追加写访问令牌。
- `LoginResult`：`Success` / `Failed` 的登录结果枚举（`as_str` 输出落库口径）。

## 关键不变量

- 成功与失败都写登录日志；访问令牌只在成功时写。
- 两个写入互相独立：任一失败只记错误日志，不影响另一个，也不阻断登录。
- 统一使用 admin 连接（`db_helper::get_admin_db_connection`）。
