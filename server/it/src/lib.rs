//! 集成测试脚手架（integration test kit）
//!
//! 面向**所有流程需求**——认证、账号、后台系统管理……都跑在这一套基座上，
//! 而不是每个功能各造一份。约定见 `server/it/README.md`：一个流程一个文件放进 `server/it/tests/`。
//!
//! 只服务测试，不参与生产构建。两层能力：
//!
//! - **L3 HTTP**：`harness()` 在测试进程内按 `main.rs` 的顺序初始化配置、连接池、
//!   JWT 密钥、事件通道与 **真实 Router**（与线上同一条中间件链：RequestId → Casbin →
//!   JWT → 审计），再用 `tower::ServiceExt::oneshot` 直接投递请求，不 bind 端口。
//! - **L2 仓储/DB**：`harness().query_i64(sql)` / `query_values` / `exec` 直接准备数据、
//!   断言落库结果，每个测试二进制跑在自己的克隆库上，互不干扰。
//!
//! 所有交互都固定跑在脚手架自己的 runtime 上（`#[tokio::test]` 每个用例一个 runtime，
//! 建在用例 runtime 上的连接池会随用例一起失效），所以用例只 await，不自己碰连接。
//!
//! 用法：
//!
//! ```ignore
//! use server_it::harness::harness;
//!
//! #[tokio::test(flavor = "multi_thread")]
//! async fn example() {
//!     let it = harness().await.expect("integration test dependencies"); // 依赖不可用会 panic
//!     let resp = it.get("/health", None).await;
//!     resp.assert_code(200);
//! }
//! ```
//!
//! 环境变量、设计取舍与已知限制见 `server/it/README.md`。

pub mod harness;
