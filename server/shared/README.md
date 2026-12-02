# server-shared

服务端**共享基础设施 crate**。放置被多个业务 crate/服务复用的基础设施实现与适配器，避免领域服务之间互相反向依赖彼此的基础设施代码。

## 职责边界

`server/*` 下的支撑 crate 各有单一职责，新增共享代码时先按此判断归属：

| crate | 职责 | 不适合放这里的内容 |
|-------|------|---------------------|
| `server-shared` | 跨业务复用、**需要外部依赖**的基础设施适配器（如 OSS/S3 封装） | 业务逻辑、纯函数工具、Web/错误类型基座 |
| `server-core` | Web/错误类型基座（`ApiError`、`AppError`） | 具体外部系统封装 |
| `server-global` | 全局状态、连接池、`project_*` 日志宏 | 大段业务/适配器实现 |
| `server-utils` | 轻量纯函数工具（加密、树操作等） | 重量级 SDK 封装 |
| `server-config` / `server-constant` / `server-resource` / `server-middleware` | 各自单一职责 | 跨模块通用基础设施 |

进入 `server-shared` 的前提：**至少被两个业务服务复用，且复用价值大于直接写在单个 service 内**。若代码只服务单个业务，应留在该 service 的 `adapters/` 下。

## 目录结构

```text
server/shared/
├── Cargo.toml
├── README.md
└── src/
    ├── lib.rs          # crate 入口，声明各共享模块
    └── oss/            # 对象存储（OSS/S3）基础设施
        ├── mod.rs      # 模块入口，汇总导出
        ├── ports.rs    # OssServicePort 端口 + PartETag/ObjectMetadata/OssConfig
        ├── errors.rs   # OssError
        └── adapter.rs  # OssServiceAdapter（AWS S3 SDK 实现）
```

约定：每个共享设施一个 `src/<name>/` 子模块，内部沿用端口-适配器风格组织（`ports.rs` 定义抽象、`adapter.rs` 提供实现、`errors.rs` 定义错误、`mod.rs` 汇总导出）。

## Features

- `default = []`
- `mock`：启用后导出 `mockall` 自动生成的 `MockOssServicePort`，供依赖方编写单元测试。

```toml
[dependencies]
server-shared = { path = "../shared" }

[dev-dependencies]
server-shared = { path = "../shared", features = ["mock"] }
```

## 使用示例

```rust
use server_shared::oss::{OssConfig, OssServicePort};

let oss_service: Box<dyn OssServicePort> =
    Box::new(server_shared::oss::OssServiceAdapter::new(config)?);
```

## 演进约束

- **禁止反向依赖业务 crate**：`server-shared` 只能依赖基础设施级 crate（如 `server-global` 的日志宏）与第三方库，绝不能依赖 `server-service`、`server-api` 等业务 crate，避免循环依赖与层级倒挂。
- 把新设施移入前，先同步更新本文档的目录结构与职责边界说明。
