# 开发工作流

## 数据库变更

1. 生成迁移骨架：

   ```bash
   make generate-schema-migration name=<table>
   make generate-data-migration name=<name>
   ```

2. 编辑 `migration/src/schemas/` 或 `migration/src/datas/` 中的 `up` 与 `down`。
3. 同步修改 `migration/src/tb.sql` 的建表语句；`sys_` 表不需要同步。
4. 执行迁移：

   ```bash
   make migrate-up
   ```

5. 重新生成实体：

   ```bash
   make generate-entity
   ```

6. 检查生成实体与 `tb.sql` 的类型、非空和枚举是否一致；不一致时执行 `make migrate-down` 后修正。

迁移必须遵循 expand/contract：只做新增表、可空列、带默认值列与索引；重命名、删除和收紧约束放到后续版本。
枚举新增值与使用该值的 DDL 必须拆到不同迁移文件。

角色、授权与 RLS 不是迁移：直接修改 `migration/src/roles.sql`，并以 root 身份执行。详见
[数据库角色](./database-roles.md)。

## 新增服务

服务按端口-适配器组织，目录结构见[后端代码风格](./code-style.md)：

1. 在 `server/service/src/{app,admin,shared}/xxx_service/` 创建 `ports.rs`、`input.rs`、`output.rs`、`errors.rs`、
   `service.rs`、`adapters/`、`mod.rs` 与 `README.md`。
2. 先写测试，使用 `mockall` 模拟端口；覆盖正常流程、边界与错误分支。
3. 在 `service.rs` 定义 `T{Service}` 与实现，端口只依赖本服务的唯一错误枚举。
4. 在 `mod.rs` 提供 `create_default_xxx_service()`；共享能力在 `initialize` 的路由装配点现场装配。
5. 在 `server/api` 实现 handler，在 `server/router` 注册路由，并在初始化处装配服务。
6. 需要后台权限的接口，补充 Casbin 策略与菜单/接口权限数据。

`app` 与 `admin` 不能互相导入；跨受众能力放 `shared/*_service`，受众只依赖 service / port。

## 接口与客户端

- 新增或修改接口时补齐 `#[utoipa::path]` 与 `ToSchema`。
- 生成 OpenAPI 与 TypeScript 客户端：

  ```bash
  make generate-openapi
  ```
## 提交前检查

```bash
make fmt
cargo test
pnpm --filter web build
pnpm --filter admin build
make app-check
```

- 后端改动至少运行相关服务的单测与受影响集成测试。
- 数据库迁移后必须运行 `make generate-entity` 并提交生成结果。
- 前端与客户端格式化使用仓库已配置工具，不引入新的格式化器。

## Git 与发布

- 功能分支：`feature/*`；合并到 `test` 后由本机手动发布测试环境；验收后合并到 `master`。
- 生产发布只接受 tag：tag 必须等于 workspace 版本 `v<Cargo.toml version>`，发布前确认该提交已合入 `master`。
- 提交信息使用 Conventional Commits：`<type>(<scope>): <subject>`，一次提交只做一件事。
- 发布流程与回滚见[后端部署](../../operations/deploy.md)与[前端部署](../../operations/frontend-deploy.md)。
