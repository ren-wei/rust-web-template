# 前端代码质量

## 文件与命名

- 目录、TypeScript 文件、组件文件使用 `kebab-case`；组件导出名使用 `PascalCase`。
- 变量与函数使用 `camelCase`，类型与组件使用 `PascalCase`，常量使用 `UPPER_SNAKE_CASE`。
- 一个文件只放一个主要导出；页面是路由入口，复杂视图拆到 `parts/` 或组件目录。
- 公共组件提供简短 README，说明用途、属性、插槽与不适用场景。

## TypeScript

- 不使用 `any`；未知类型优先使用泛型或 `unknown` 后收窄。
- API 请求与响应使用 `api-doc` 生成的类型，不手写重复接口。
- 可枚举字段使用联合类型或枚举，不用裸字符串。
- 路由参数、组件 props、插槽参数显式声明类型。
- 外部数据在边界校验；不要假设接口一定返回预期结构。

## Vue

- 使用 `<script setup lang="ts">` 与组合式 API。
- 页面只负责路由参数、数据加载与布局；业务逻辑抽到 composable 或 `parts/`。
- 组件 props 使用类型声明并提供默认值；事件显式声明。
- 避免深层嵌套与超长组件；一个组件只承担一个职责。
- 列表渲染使用稳定 `key`；不要用索引作为可增删列表的 key。

## 状态与请求

- 全局状态使用 Pinia；只放跨页面共享的数据，页面局部状态留在组件内。
- 请求统一走 `api-doc` 客户端与封装的 axios 实例，不在页面里拼接 base URL。
- 处理加载、空态、错误与重试；不要静默失败。
- 并发请求注意竞态：旧请求晚到时不能覆盖新结果。
- 令牌、用户信息等敏感数据按现有 store 与存储策略处理，不写入日志。

## 样式

- 统一使用 Tailwind CSS；复杂样式写普通 CSS 类，类名使用 `kebab-case`。
- 不在自定义类中使用 `@apply`。
- 不使用标签选择器与 ID 选择器（`#app` 除外）。
- 前台站优先使用 Vant，后台优先使用 Naive UI；不要为单个页面引入新的 UI 库。

## 测试

- 优先测试纯函数、composable 与关键交互，不测试实现细节。
- Mock 网络与浏览器存储等外部依赖；不 mock 被测业务逻辑。
- 一个测试只验证一个行为；断言结果而不是调用次数。
- 现有测试使用项目已配置工具；新增测试框架前先确认仓库是否已有约定。

## Git 与检查

- 分支：`feature/* → test → master`；测试与生产发布都由本机脚本手动执行，生产要求与 workspace 版本一致的 tag。
- 提交信息使用 Conventional Commits：`<type>(<scope>): <subject>`。
- 一次提交只做一件事；避免 `update`、`fix bug` 这类模糊描述。
- 提交前运行对应站点的构建与类型检查：

  ```bash
  pnpm --filter web build
  pnpm --filter admin build
  ```
