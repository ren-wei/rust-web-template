//! 集成测试脚手架：一次初始化，全文件复用
//!
//! 初始化顺序刻意与 `server/bin/src/main.rs` 保持一致（少了 mongo / access_key /
//! scheduler / bind 端口这几步），这样测的就是线上那套装配结果，而不是另造一份。
//! [`oss::FakeOss`] 提供内存对象存储替身：新增带 OSS 依赖的业务后，
//! 装配时用它替换真实适配器，测试不需要网络与真实桶（见 `oss.rs` 的说明）。
//!
//! 依赖（PostgreSQL、Redis）不可用时 `harness()` 直接 panic：集成测试不会静默跳过，
//! 先执行 `make deps-up` 再跑测试。

pub mod db;
pub mod fixtures;
pub mod http;
pub mod oss;

use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, OnceLock};
use std::time::Duration;

use axum::Router;
use axum::body::Body;
use axum::extract::ConnectInfo;
use axum::http::Request;
use sea_orm::{DatabaseConnection, QueryResult, TryGetable};
use serde::Deserialize;
use serde_json::Value;
use tokio::sync::Mutex;
use tower::ServiceExt as _;

use server_constant::definition::Audience;
use server_core::web::auth::Claims;
use server_core::web::jwt::JwtUtils;

pub use http::Resp;
pub use oss::{FAKE_OSS_HOST, FakeOss, OssCall, OssOp};

/// 默认配置文件（相对仓库根目录；环境变量 `IT_CONFIG_FILE` 可覆盖）
///
/// 用本机开发配置（debug 构建读的也是它）：依赖走 `make deps-up`，DB 直连 5432。
/// 部署环境的两份配置（application-test.yaml = 测试服务器、application.yaml = 生产）
/// 端口与依赖栈都不同，套进来会把测试库连到别的实例上。
const DEFAULT_CONFIG: &str = "server/resources/application-dev.yaml";
/// 克隆模板库名（环境变量 `IT_TEMPLATE_DB` 可覆盖）
const DEFAULT_TEMPLATE_DB: &str = "it_template";
/// 独立测试库名前缀（环境变量 `IT_DB_PREFIX` 可覆盖）
const DEFAULT_DB_PREFIX: &str = "it";

/// 注入给每个请求的客户端地址。
///
/// 线上由 `axum::serve(...into_make_service_with_connect_info::<SocketAddr>())` 注入，
/// 而 `oneshot` 直接打 Router 没有这一层——`ConnectInfo<SocketAddr>`、
/// 登录日志里的客户端 IP 等都会缺，所以这里按同样方式补上。
const TEST_CLIENT_ADDR: SocketAddr =
    SocketAddr::new(IpAddr::V4(Ipv4Addr::new(127, 0, 0, 1)), 52_333);

/// App 用户种子密码的 argon2id 哈希（明文 `123456`，与种子管理员同一串）
const APP_USER_PASSWORD_HASH: &str = "$argon2id$v=19$m=19456,t=2,p=1$8TC8kz2KUf0ytBWeFn5CZA$UgL+qvhpeNyijDBfL4A90KjdXOJ7tNP77RrufQhOkgg";

static HARNESS: OnceLock<Harness> = OnceLock::new();
/// 依赖不可用时只尝试一次，后续用例直接失败
static UNAVAILABLE: AtomicBool = AtomicBool::new(false);
/// 依赖不可用或初始化失败的原因；panic 时据此给出可直接排查的信息
static UNAVAILABLE_REASON: OnceLock<String> = OnceLock::new();
static INIT_LOCK: Mutex<()> = Mutex::const_new(());
static RUNTIME: OnceLock<tokio::runtime::Runtime> = OnceLock::new();

/// 脚手架自己的运行时。
///
/// **为什么必须有它**：`#[tokio::test]` 给每个用例各建一个 runtime，用例结束就销毁；
/// 而脚手架是进程级状态（连接池、事件监听器、后台任务），如果建在某个用例的 runtime 上，
/// 该用例一结束，池里的连接就随 runtime 一起失效，下一个用例会卡在
/// `Connection pool timed out`（踩过一次）。所以初始化与所有交互都固定跑在这个 runtime 上。
fn runtime() -> &'static tokio::runtime::Runtime {
    RUNTIME.get_or_init(|| {
        tokio::runtime::Builder::new_multi_thread()
            .worker_threads(4)
            .thread_name("server-it")
            .enable_all()
            .build()
            .expect("创建集成测试 runtime 失败")
    })
}

/// 把 future 丢到脚手架 runtime 上执行，再在调用方的 runtime 上 await 结果
async fn on_runtime<F, T>(future: F) -> T
where
    F: std::future::Future<Output = T> + Send + 'static,
    T: Send + 'static,
{
    runtime()
        .spawn(future)
        .await
        .expect("脚手架 runtime 上的任务 panic 或被取消")
}

/// 一次集成测试进程的上下文
pub struct Harness {
    router: Router,
    db: Arc<DatabaseConnection>,
    database: String,
    redis_url: Option<String>,
    admin_token: String,
    /// 建模板库 / 造临时库用的超级用户连接串（见 `superuser_url`）
    superuser_url: String,
    /// 内存对象存储替身（业务接入 OSS 后在装配处注入）
    oss: Arc<FakeOss>,
    /// 模板模式下持有的「维护库」连接：进程存活期间持有 `rt_it:db:<database>`
    /// 咨询锁，别的进程据此判断这个测试库还有人用（残留库清理时跳过）。
    _guard: Option<DatabaseConnection>,
}

impl Harness {
    /// 被测 Router（与线上同一条中间件链，未 bind 端口）
    pub fn router(&self) -> &Router {
        &self.router
    }

    /// 本次运行使用的数据库名
    pub fn database(&self) -> &str {
        &self.database
    }

    /// 内置管理员 Token（模板唯一的种子账号：`sys_user.id=1` / `ROLE_SUPER` / `domain=built-in`）
    pub fn admin_token(&self) -> &str {
        &self.admin_token
    }

    /// 超级用户连接串（与建模板库用的是同一个，见 [`superuser_url`]）
    ///
    /// 需要**自己造一个库**的用例用它（例如「老库追赶迁移」：模板克隆出来的库已经是
    /// 全量迁移之后的样子，测不出升级路径，见 `it/tests/schema_contract.rs`）。
    pub fn superuser_url(&self) -> &str {
        &self.superuser_url
    }

    /// 内存对象存储：造「客户端已直传」的数据、断言服务端对 OSS 的调用
    ///
    /// 线上由客户端直连 OSS 的字节（分片、已存在对象）在测试里用
    /// [`FakeOss::stage_part`] / [`FakeOss::put_object`] 补上，服务端拿到的
    /// 预签名 URL、对象元数据、`move_object` 结果都由这份内存状态给出。
    pub fn oss(&self) -> &Arc<FakeOss> {
        &self.oss
    }

    /// 建（或复用）一个 App 用户并返回用户 ID
    ///
    /// 密码固定是 `123456`（与种子管理员同一串 argon2 哈希），需要登录流程时可以直接用。
    pub async fn ensure_app_user(&self, username: &str) -> i32 {
        // 用户名只是显示名、允许重复，复用与定位都用邮箱
        let email = format!("{username}@it.test");
        self.exec(&format!(
            "INSERT INTO tb_user (username, password, email, status) \
             VALUES ('{username}', '{APP_USER_PASSWORD_HASH}', '{email}', 'enabled') \
             ON CONFLICT (email) DO UPDATE SET username = EXCLUDED.username"
        ))
        .await
        .expect("准备 App 用户失败");

        let user_id = self
            .query_i64(&format!(
                "SELECT id AS v FROM tb_user WHERE email = '{email}'"
            ))
            .await;

        user_id.try_into().expect("用户 ID 超出 i32")
    }

    /// 主 Redis 连接（测试里插/读缓存用），不可用时返回 `None`
    pub async fn redis_conn(&self) -> Option<redis::aio::MultiplexedConnection> {
        let url = self.redis_url.clone()?;
        on_runtime(async move {
            let client = redis::Client::open(url).ok()?;
            client.get_multiplexed_async_connection().await.ok()
        })
        .await
    }

    /// 投递一个请求，走完整中间件链
    pub async fn call(&self, mut req: Request<Body>) -> Resp {
        req.extensions_mut().insert(ConnectInfo(TEST_CLIENT_ADDR));
        let router = self.router.clone();

        on_runtime(async move {
            let response = router
                .oneshot(req)
                .await
                .expect("Router 调用失败（中间件不应 panic）");
            Resp::from_response(response).await
        })
        .await
    }

    pub async fn get(&self, path: &str, token: Option<&str>) -> Resp {
        self.call(http::get_req(path, token)).await
    }

    pub async fn post_empty(&self, path: &str, token: Option<&str>) -> Resp {
        self.call(http::post_empty_req(path, token)).await
    }

    pub async fn delete(&self, path: &str, token: Option<&str>) -> Resp {
        self.call(http::delete_req(path, token)).await
    }

    pub async fn post_form(&self, path: &str, token: Option<&str>, form: &[(&str, &str)]) -> Resp {
        self.call(http::post_form_req(path, token, form)).await
    }

    pub async fn post_json(&self, path: &str, token: Option<&str>, body: &Value) -> Resp {
        self.call(http::post_json_req(path, token, body)).await
    }

    pub async fn put_json(&self, path: &str, token: Option<&str>, body: &Value) -> Resp {
        self.call(http::put_json_req(path, token, body)).await
    }

    /// 执行 SQL 并返回结果行（跑在脚手架 runtime 上）
    pub async fn query_rows(&self, sql: &str) -> Vec<QueryResult> {
        let connection = Arc::clone(&self.db);
        let sql = sql.to_string();
        on_runtime(async move { db::query_rows(&connection, &sql).await }).await
    }

    /// 取单个整数（SQL 里请把目标列写成 `AS v`）
    pub async fn query_i64(&self, sql: &str) -> i64 {
        let connection = Arc::clone(&self.db);
        let sql = sql.to_string();
        on_runtime(async move { db::query_i64(&connection, &sql).await }).await
    }

    /// 取单列结果（SQL 里请把目标列写成 `AS v`）
    pub async fn query_values<T>(&self, sql: &str) -> Vec<T>
    where
        T: TryGetable + Send + 'static,
    {
        let connection = Arc::clone(&self.db);
        let sql = sql.to_string();
        on_runtime(async move { db::query_values::<T>(&connection, &sql).await }).await
    }

    /// 执行 SQL（准备数据用）
    pub async fn exec(&self, sql: &str) -> Result<(), String> {
        let connection = Arc::clone(&self.db);
        let sql = sql.to_string();
        on_runtime(async move { db::exec(&connection, &sql).await }).await
    }

    /// 在脚手架 runtime 上执行一段直接调用 `server_service` 的业务代码
    ///
    /// **必须在脚手架 runtime 上跑**：`sqlx` 归还连接走 `Drop → spawn(return_to_pool)`，
    /// 若这段代码跑在 `#[tokio::test]` 自己的 runtime 上，用例一结束 runtime 就被销毁，
    /// 归还任务永远不会执行，池里的 permit 就泄漏了——后续用例会莫名卡在
    /// `Connection pool timed out`。凡是绕过 Router、直接 `server_service::...` 的调用都要用它。
    pub async fn on_pool_runtime<F, T>(&self, future: F) -> T
    where
        F: std::future::Future<Output = T> + Send + 'static,
        T: Send + 'static,
    {
        on_runtime(future).await
    }
}

/// 依赖不可用或初始化失败的原因
#[derive(Debug)]
pub struct SetupError(pub String);

impl std::fmt::Display for SetupError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// 获取（并按需初始化）本次运行唯一的测试上下文。
///
/// 依赖不可用或初始化失败时直接 panic，绝不让用例静默跳过。
pub async fn harness() -> Option<&'static Harness> {
    if let Some(harness) = HARNESS.get() {
        return Some(harness);
    }
    if UNAVAILABLE.load(Ordering::SeqCst) {
        panic_dependencies_unavailable();
    }

    // 初始化整段都跑在脚手架 runtime 上（并发用例会在这里排队，只真正初始化一次）
    initialize().await;
    if let Some(harness) = HARNESS.get() {
        return Some(harness);
    }
    panic_dependencies_unavailable()
}

/// 依赖不可用直接让用例失败，并带上初始化阶段记录的原因。
fn panic_dependencies_unavailable() -> ! {
    let reason = UNAVAILABLE_REASON
        .get()
        .map(String::as_str)
        .unwrap_or("harness initialization did not produce a test context");
    panic!("integration test dependencies are unavailable: {reason}");
}

/// 幂等初始化：`cargo test` 默认并行跑同一文件里的用例，这里保证只跑一次。
///
/// 初始化放在**专用线程 + 脚手架 runtime** 上，原因有两个：
/// 1. 连接池/监听器必须建在长期存活的 runtime 上（见 `runtime()` 的说明）；
/// 2. `initialize_event_channel()` 返回的 future 不是 `Send`（事件监听器是
///    `Box<dyn Fn...>`），没法 `spawn` 进 runtime，只能用 `block_on` 驱动，
///    而用例自己就在 runtime 里、直接 `block_on` 会 panic——于是另起一个线程当那个「外面」。
async fn initialize() {
    if HARNESS.get().is_some() || UNAVAILABLE.load(Ordering::SeqCst) {
        return;
    }

    let (sender, receiver) = tokio::sync::oneshot::channel();
    std::thread::Builder::new()
        .name("server-it-init".to_string())
        .spawn(move || {
            runtime().block_on(async {
                if HARNESS.get().is_some() || UNAVAILABLE.load(Ordering::SeqCst) {
                    return;
                }
                let _guard = INIT_LOCK.lock().await;
                if HARNESS.get().is_some() || UNAVAILABLE.load(Ordering::SeqCst) {
                    return;
                }

                match build().await {
                    Ok(harness) => {
                        let _ = HARNESS.set(harness);
                    },
                    Err(error) => {
                        let _ = UNAVAILABLE_REASON.set(error.0.clone());
                        UNAVAILABLE.store(true, Ordering::SeqCst);
                        // 写在脚手架线程上，libtest 的输出捕获抓不到——正好让失败原因永远可见
                        eprintln!(
                            "[it] integration test setup failed: {error}\n     \
                             (dependencies not up? `make deps-up`)"
                        );
                    },
                }
            });
            let _ = sender.send(());
        })
        .expect("创建初始化线程失败");

    let _ = receiver.await;
}

async fn build() -> Result<Harness, SetupError> {
    enter_repo_root();

    // 默认不装日志订阅器：初始化会打大量 SQL 日志，需要时用 RUST_LOG 打开
    if std::env::var("RUST_LOG").is_ok() {
        server_initialize::initialize_log_tracing()
            .await
            .map_err(|err| SetupError(format!("初始化日志失败: {err}")))?;
    }

    let config_path = env_or("IT_CONFIG_FILE", DEFAULT_CONFIG);
    let base = BaseConfig::load(&config_path)?;
    let superuser_url = superuser_url(&base);

    let (database, connection, guard) = if use_template_clone() {
        let template = env_or("IT_TEMPLATE_DB", DEFAULT_TEMPLATE_DB);
        let prefix = env_or("IT_DB_PREFIX", DEFAULT_DB_PREFIX);
        let target = format!("{prefix}_{}", std::process::id());
        let rebuild = std::env::var("IT_REBUILD_TEMPLATE").is_ok_and(|value| value == "1");

        let prepared = db::prepare(&superuser_url, &template, &prefix, &target, rebuild)
            .await
            .map_err(SetupError)?;
        override_database_url_env(&base, &target);
        (prepared.database, prepared.root, Some(prepared.guard))
    } else {
        // 复用配置文件里的库（用于审计某个已有环境，例如排查 dev 库的 roles.sql 漂移）
        db::probe(&superuser_url).await.map_err(SetupError)?;
        let connection = db::connect(&base.root_database.url)
            .await
            .map_err(|e| SetupError(format!("连接 root 库失败: {e}")))?;
        (
            db::database_name(&base.admin_database.url),
            connection,
            None,
        )
    };

    // 集成测试用不到大连接池，而且很多环境（dev 集群等）连接数上限很紧：
    // 四个角色各留 1~4 条，避免把共享集群的连接占满（表现为 pool timeout）
    override_pool_size_env();

    // Redis 是硬依赖：`init_primary_redis()` 连不上会直接 process::exit(1)，把测试进程带走，
    // 所以必须先探测，连不上就让测试直接失败
    if !redis_alive(base.redis_url()).await {
        return Err(SetupError(format!(
            "Redis 不可用（{}）",
            base.redis_url().unwrap_or("未在配置里声明 redis.url")
        )));
    }

    let init_error =
        |step: &str, err: server_initialize::InitError| SetupError(format!("{step}: {err}"));
    server_initialize::initialize_config_with_env(&config_path, None)
        .await
        .map_err(|err| init_error("初始化配置失败", err))?;
    server_initialize::init_primary_s3()
        .await
        .map_err(|err| init_error("初始化对象存储失败", err))?;
    server_initialize::init_xdb()
        .await
        .map_err(|err| init_error("初始化 IP 库失败", err))?;
    server_initialize::init_database_connections()
        .await
        .map_err(|err| init_error("初始化数据库连接失败", err))?;
    server_initialize::init_db_pools()
        .await
        .map_err(|err| init_error("初始化数据库连接池失败", err))?;
    server_initialize::initialize_keys_and_validation()
        .await
        .map_err(|err| init_error("初始化 JWT 失败", err))?;
    server_initialize::initialize_event_channel().await;
    server_initialize::init_primary_redis()
        .await
        .map_err(|err| init_error("初始化 Redis 失败", err))?;

    let router = server_initialize::initialize_router()
        .await
        .map_err(|err| init_error("装配 Router 失败", err))?;
    // 内存对象存储替身：业务接入 OSS 后在装配处用它替换真实适配器。
    let oss = Arc::new(FakeOss::new());

    let admin_token = build_admin_token().await;
    let redis_url = base.redis_url().map(str::to_string);

    Ok(Harness {
        router,
        db: Arc::new(connection),
        database,
        redis_url,
        admin_token,
        superuser_url,
        oss,
        _guard: guard,
    })
}

/// 缺省克隆独立测试库；`IT_MODE=shared` 时直接用配置里的库
fn use_template_clone() -> bool {
    !std::env::var("IT_MODE").is_ok_and(|mode| mode == "shared")
}

/// 建模板/克隆库/执行 `roles.sql` 用的超级用户连接串。
///
/// 默认取配置里的 root 连接串（正常环境 root 就是依赖容器实例的超级用户，
/// 见 compose.yaml 的 `POSTGRES_USER=root`）；集群超级用户另有其人时用
/// `IT_SUPERUSER_URL` 覆盖（角色 root 仍需是超级用户，roles.sql 会自己检查）。
fn superuser_url(base: &BaseConfig) -> String {
    std::env::var("IT_SUPERUSER_URL")
        .or_else(|_| std::env::var("APP__ROOT_DATABASE__URL"))
        .unwrap_or_else(|_| base.root_database.url.clone())
}

/// 让配置加载指向本次运行的库：配置优先级是「环境变量 > 配置文件」
fn override_database_url_env(base: &BaseConfig, database: &str) {
    for (key, url) in [
        ("APP__ROOT_DATABASE__URL", &base.root_database.url),
        ("APP__ADMIN_DATABASE__URL", &base.admin_database.url),
        ("APP__CUSTOMER_DATABASE__URL", &base.customer_database.url),
        ("APP__GUEST_DATABASE__URL", &base.guest_database.url),
    ] {
        // SAFETY: 发生在任何业务线程读取环境变量之前，且被 `INIT_LOCK` 串行化
        unsafe { std::env::set_var(key, db::with_database(url, database)) };
    }
}

/// 收紧连接池规模（四个角色的 url 之外的连接参数）
fn override_pool_size_env() {
    for prefix in [
        "APP__ROOT_DATABASE",
        "APP__ADMIN_DATABASE",
        "APP__CUSTOMER_DATABASE",
        "APP__GUEST_DATABASE",
    ] {
        // SAFETY: 同 `override_database_url_env`，发生在初始化之前且被 `INIT_LOCK` 串行化
        unsafe {
            std::env::set_var(format!("{prefix}__MAX_CONNECTIONS"), "4");
            std::env::set_var(format!("{prefix}__MIN_CONNECTIONS"), "1");
        }
    }
}

/// 管理员 Token：字段与 `SysAuthService::login` 签发的一致（角色 + 域走 casbin 校验）
/// 内置管理员的 Token
///
/// 登录名取库里的真实值，而不是写死 `sub`：Token 的 `username` claim 会被
/// 「记录操作人」这类功能直接落库（例如操作日志的 `operator_name`），
/// 写死会让集成测试里的操作人与线上不一致。
async fn build_admin_token() -> String {
    let username = match server_service::db_helper::get_admin_db_connection().await {
        Ok(connection) => db::query_values::<String>(
            connection,
            "SELECT username AS v FROM sys_user WHERE id = 1",
        )
        .await
        .into_iter()
        .next()
        .unwrap_or_else(|| "root".to_string()),
        // 拿不到连接时退回 `sub`，只影响 Token 里的展示名，不影响鉴权
        Err(_) => "root".to_string(),
    };

    test_token_with_username(
        Audience::ManagementPlatform,
        "1",
        &username,
        "ROLE_SUPER",
        "built-in",
    )
    .await
}

/// 按线上同一套密钥签发一个 Token（`sub` 为 `sys_user.id`，角色走 casbin 校验）
///
/// 用例想换受众/角色时用它，例如验证「App 的 Token 打管理端接口必须 401」。
pub async fn test_token(audience: Audience, sub: &str, role: &str, domain: &str) -> String {
    test_token_with_username(audience, sub, sub, role, domain).await
}

/// 同 [`test_token`]，但登录名（`username` claim）与 `sub` 分开指定
///
/// 管理端的 `username` 会被写进业务表（操作人），集成测试要还原真实登录名时用它。
pub async fn test_token_with_username(
    audience: Audience,
    sub: &str,
    username: &str,
    role: &str,
    domain: &str,
) -> String {
    let claims = Claims::new(
        sub.to_string(),
        audience.as_str().to_string(),
        username.to_string(),
        vec![role.to_string()],
        domain.to_string(),
        None,
    );
    JwtUtils::generate_token(&claims)
        .await
        .expect("生成 Token 失败（JWT 密钥未初始化？）")
}

async fn redis_alive(url: Option<&str>) -> bool {
    let Some(url) = url else {
        return false;
    };
    let Ok(client) = redis::Client::open(url) else {
        return false;
    };

    let ping = async {
        let mut conn = client.get_multiplexed_async_connection().await?;
        let pong: String = redis::cmd("PING").query_async(&mut conn).await?;
        Ok::<String, redis::RedisError>(pong)
    };

    matches!(
        tokio::time::timeout(Duration::from_secs(5), ping).await,
        Ok(Ok(_))
    )
}

/// 让测试进程的 CWD 落在仓库根目录，返回根目录路径
pub fn enter_repo_root() -> PathBuf {
    let root = repo_root();
    if std::env::current_dir().ok().as_deref() != Some(root.as_path())
        && let Err(e) = std::env::set_current_dir(&root)
    {
        panic!("切换到仓库根目录 {} 失败: {e}", root.display());
    }
    root
}

/// 仓库根目录
///
/// 被测代码里有不少**相对仓库根目录**的资源路径（`server/resources/rbac_model.conf`、
/// xdb 的 ip2region 库…）：服务进程由 `make run-server` 在根目录启动，而 cargo 跑测试时
/// CWD 是 crate 目录（`server/it`），不切过去这些相对路径会全部找不到。
pub fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("server/ 目录")
        .parent()
        .expect("仓库根目录")
        .to_path_buf()
}

fn env_or(key: &str, default: &str) -> String {
    std::env::var(key).unwrap_or_else(|_| default.to_string())
}

/// 配置文件里测试用得到的那几项
#[derive(Debug, Deserialize)]
struct BaseConfig {
    root_database: DatabaseUrl,
    admin_database: DatabaseUrl,
    customer_database: DatabaseUrl,
    guest_database: DatabaseUrl,
    #[serde(default)]
    redis: Option<RedisUrl>,
}

impl BaseConfig {
    fn load(path: &str) -> Result<Self, SetupError> {
        let text = std::fs::read_to_string(path)
            .map_err(|e| SetupError(format!("读取配置 {path} 失败: {e}")))?;
        serde_yaml::from_str(&text).map_err(|e| SetupError(format!("解析配置 {path} 失败: {e}")))
    }

    fn redis_url(&self) -> Option<&str> {
        self.redis.as_ref().map(|redis| redis.url.as_str())
    }
}

#[derive(Debug, Deserialize)]
struct DatabaseUrl {
    url: String,
}

#[derive(Debug, Deserialize)]
struct RedisUrl {
    url: String,
}
