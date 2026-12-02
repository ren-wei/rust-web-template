# api-doc

API 文档，用于前端项目直接引用

## 目录结构

```
api-doc/
├── src/
│   ├── base.ts          # 基础请求方法封装
│   ├── index.ts         # 模块统一导出
│   ├── admin/           # 管理后台 API
│   │   ├── user.ts      # 用户管理 API
│   │   ├── role.ts      # 角色管理 API
│   │   ├── accessKey.ts # 访问密钥管理 API
│   │   ├── authentication.ts # 认证授权 API
│   │   ├── domain.ts    # 域名管理 API
│   │   ├── endpoint.ts  # 接口端点管理 API
│   │   ├── loginLog.ts  # 登录日志 API
│   │   ├── menu.ts      # 菜单管理 API
│   │   ├── operationLog.ts # 操作日志 API
│   │   ├── organization.ts # 组织管理 API
│   │   └── file.ts      # 文件管理 API
│   └── app/             # 应用端 API（待添加）
├── package.json
└── tsconfig.json
```

## 编写规范

### 1. 文件组织

- **一个模块一个文件**，与后端模块保持一致
- `admin` 下的 API 定义在 `admin` 目录下
- `app` 下的 API 定义在 `app` 目录下
- 模块在 `index.ts` 中统一导出

### 2. 后端 API 定义位置

编写 API 前，需要到后端查找对应的定义：

| 后端位置 | 说明 |
|---------|------|
| `server/api/src/admin/` | API 接口实现（函数名、参数、返回值） |
| `server/router/src/admin/` | 路由配置（URL 路径、HTTP 方法） |
| `server/model/src/admin/input/` | 输入参数类型定义（Input） |
| `server/model/src/admin/entities/` | 实体模型定义（Model） |
| `server/model/src/admin/output/` | 输出类型定义（Output） |
| `server/core/src/web/page.rs` | 分页相关类型定义 |

### 3. 编写步骤

以编写角色管理 API 为例：

1. **查看路由配置** - `server/router/src/admin/sys_role_route.rs`
   - 获取 API 路径和 HTTP 方法
   - 例如：`GET /role` 获取角色列表

2. **查看 API 实现** - `server/api/src/admin/sys_role_api.rs`
   - 获取函数签名、参数类型、返回值类型
   - 例如：`get_paginated_roles(params: RolePageRequest) -> PaginatedData<SysRoleModel>`

3. **查看类型定义**
   - 输入类型：`server/model/src/admin/input/sys_role.rs`
   - 实体模型：`server/model/src/admin/entities/sys_role.rs`
   - 枚举类型：`server/model/src/admin/entities/sea_orm_active_enums.rs`

4. **编写 API 文件** - `src/admin/role.ts`
   - API 函数定义在前
   - 类型定义在后
   - 类型名称与后端保持一致

### 4. 代码规范

- **统一使用 `base.ts` 中定义的基础方法**
  - `requestGet<P, R>(url, params?)` - GET 请求
  - `requestPost<T, R>(url, body?)` - POST 请求
  - `requestPut<T, R>(url, body?)` - PUT 请求
  - `requestDelete<P, R>(url, params?)` - DELETE 请求

- **API 定义格式**
```typescript
/**
 * 获取角色分页列表
 * @param params 分页查询参数
 * @returns 分页角色列表
 */
export function getPaginatedRoles(params: RolePageRequest): Promise<PaginatedData<SysRoleModel>> {
    return requestGet("/role", params);
}
```

- **类型定义格式**
```typescript
/**
 * 角色模型
 */
export interface SysRoleModel {
    /** 角色ID */
    id: string;
    /** 角色编码 */
    code: string;
    // ...
}

/**
 * 状态枚举
 */
export enum Status {
    Banned = "banned",
    Disabled = "disabled",
    Enabled = "enabled",
}
```

### 5. 导出规范

在 `src/index.ts` 中按命名空间导出：

```typescript
export * as UserApi from "./admin/user";
export * as RoleApi from "./admin/role";
```

前端使用方式：
```typescript
import { RoleApi } from "api-doc";

// 调用 API
const roles = await RoleApi.getPaginatedRoles({ current: 1, size: 10 });
```

## 自动生成（scripts/generate.ts）

`src/app/*.ts` 和 `src/index.ts` 的生成段由 `scripts/generate.ts` 从 `openapi.json` 生成，**请勿手动修改生成产物**。需要调整接口路径、参数或响应类型时，先修改后端 OpenAPI 注解/路由，再执行生成命令。

### Node 版本要求

`scripts/generate.ts` 依赖 Node.js 的 TypeScript type stripping 能力：

- Node.js `22.18.0+`：type stripping 默认启用，可直接执行 `.ts` 文件。
- Node.js `22.14.0` 不能裸执行 `.ts`，会报 `ERR_UNKNOWN_FILE_EXTENSION`；请通过 nvm 切换到 `22.18.0+` 后再执行生成命令。

该能力只擦除类型，不做类型检查，也不会读取 `tsconfig.json` 做路径映射或语法降级；生成脚本应保持为可擦除的 TypeScript。

### 生成流程

```bash
# 在仓库根目录生成 openapi.json，并同步生成 api-doc TS 客户端
make generate-openapi

# 仅当 openapi.json 已经是最新时，才在 api-doc 目录单独生成 TS 客户端
pnpm generate
```

### 命名与映射规则

- **类型名 = 后端 schema 名**，不做 `Input/Output` 重命名（如 `InitUploadRequest`、`UploadTaskStatusSchema`）。
- **函数名 = operationId 转 camelCase**（如 `init_upload` → `initUpload`）。
- **响应剥壳**：`XxxApiResponse` 包装自动取 `data` 字段；分页响应（含 `records/current/size/total`）生成 `Promise<PaginatedData<T>>`；无响应体生成 `Promise<void>`。
- **枚举**：OpenAPI 中的 string enum 生成 TS enum，值保持后端序列化值（如 `UploadTaskStatusSchema.Pending = "pending"`）。
- **路径参数**前置为函数参数，URL 内自动 `encodeURIComponent`。
- **`allOf`（后端 `serde(flatten)` 的请求体）**合并成一个扁平 interface：
  后端用 `#[schema(inline)]` 声明，例如 `UpdateRoleInput` 直接暴露 `id` 与角色字段。

### index.ts 分界

`src/index.ts` 由生成器重写：上方为手写模块导出（`scripts/generate.ts` 中的 `handwrittenExports`），下方为生成模块导出。新模块接入生成后，从 `handwrittenExports` 移除对应行即可。
