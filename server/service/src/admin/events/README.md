# events（后台登录事件定义）

登录链路落库用的事件结构体：每个事件自带 `handle(db)`，把自身写入对应表。

- **形态**：函数形态原语（事件结构 + 写入函数，无端口/适配器）。
  判定规则见 code-style.md「服务形态」。

## 提供什么

- [`LoginLogEvent`](login_log_event.rs)：一次登录的结果（成功或失败），
  写入 `sys_login_log`。
- [`AccessTokenEvent`](access_token_event.rs)：登录成功签发的令牌对与登录上下文，
  写入 `sys_tokens`（状态 Active）。

## 关键不变量

- 事件只做「把自己这一行写进去」，不做编排、不感知彼此；组合逻辑在
  `admin/event_handlers`。
