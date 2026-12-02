use std::net::SocketAddr;

use server_initialize::{InitError, project_error, project_info};

#[tokio::main]
async fn main() {
    if let Err(err) = run().await {
        project_error!("Server startup failed: {}", err);
        std::process::exit(1);
    }
}

/// 按顺序完成启动初始化；任一步失败都直接返回错误，由 [`main`] 终止进程。
async fn run() -> Result<(), InitError> {
    let config_path = if cfg!(debug_assertions) {
        // 本机开发 / 集成测试用的配置（部署环境见 application-test.yaml / application.yaml）
        "server/resources/application-dev.yaml"
    } else {
        "server/resources/application.yaml"
    };

    if let Err(err) = server_initialize::initialize_log_tracing().await {
        eprintln!("Failed to initialize log tracing: {err}");
        std::process::exit(1);
    }

    // 使用多实例环境变量优先的配置加载方式
    // 支持单个配置项和多实例配置的环境变量覆盖
    server_initialize::initialize_config_with_multi_instance_env(config_path, None).await?;
    server_initialize::init_primary_s3().await?;
    server_initialize::init_xdb().await?;
    // 初始化三角色数据库连接（admin, customer, guest）
    server_initialize::init_database_connections().await?;
    server_initialize::init_db_pools().await?;
    server_initialize::initialize_keys_and_validation().await?;
    server_initialize::initialize_event_channel().await;

    server_initialize::init_primary_redis().await?;
    server_initialize::init_primary_mongo().await?;
    server_initialize::init_mongo_pools().await?;

    // build our application with routes
    let app = server_initialize::initialize_router().await?;

    //需要初始化验证器init_validators之后才能初始化访问密钥
    server_initialize::initialize_access_key().await?;
    server_initialize::initialize_scheduler().await?;

    // 优先使用 systemd socket activation 传入的监听 socket，否则按配置地址 bind
    let listener = server_initialize::get_server_listener().await?;

    // 便于验证零停机重启时新旧进程的切换
    project_info!("Server process started, pid={}", std::process::id());

    // run it
    axum::serve(
        listener,
        app.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .with_graceful_shutdown(shutdown_signal())
    .await?;

    project_info!("Server exited after draining in-flight requests");
    Ok(())
}

/// 收到 SIGTERM（systemd、`docker stop` 都会发）或 Ctrl-C 后开始优雅关闭：
/// 停止接受新连接，等在途请求处理完后退出；兜底超时交给 systemd / docker 控制
async fn shutdown_signal() {
    let ctrl_c = async {
        let _ = tokio::signal::ctrl_c().await;
    };

    #[cfg(unix)]
    let terminate = async {
        match tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()) {
            Ok(mut signal) => {
                signal.recv().await;
            },
            Err(e) => {
                project_error!("Failed to install SIGTERM handler: {}", e);
                std::future::pending::<()>().await;
            },
        }
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => project_info!("Received Ctrl-C, draining in-flight requests"),
        _ = terminate => project_info!("Received SIGTERM, draining in-flight requests"),
    }
}
