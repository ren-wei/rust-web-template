use sea_orm::{ConnectOptions, Database, DatabaseConnection};
use server_config::{Config, DatabaseConfig};
use server_config::{DatabasesInstancesConfig, OptionalConfigs};
use server_global::global::{self, GLOBAL_DB_POOL, get_config};
use server_global::{project_error, project_info};
use std::sync::Arc;
use std::time::Duration;

use crate::{InitError, InitResult, sql_logging_init::attach_statement_logging};

/// 初始化所有数据库连接
///
/// 同时初始化 Admin、Customer、Guest 三个角色的数据库连接池
pub async fn init_database_connections() -> InitResult {
    // 获取主配置
    let config = global::get_config::<Config>().await;

    match config {
        Some(cfg) => {
            init_admin_connection(&cfg.admin_database).await?;
            init_customer_connection(&cfg.customer_database).await?;
            init_guest_connection(&cfg.guest_database).await?;
            Ok(())
        },
        None => {
            project_error!("Config not found, cannot initialize database connections");
            Err("config not found when initializing database connections".into())
        },
    }
}

/// 初始化 Admin 数据库连接
///
/// 用于后台管理系统，拥有业务全表读写权限
async fn init_admin_connection(db_config: &DatabaseConfig) -> InitResult {
    let database = create_connection(db_config)
        .await
        .map_err(|e| -> InitError {
            project_error!("Failed to connect to admin database: {}", e);
            format!("failed to connect to admin database: {e}").into()
        })?;
    global::init_admin_db_pool(database).map_err(|_| -> InitError {
        project_error!("Admin database pool already initialized");
        "admin database pool already initialized".into()
    })?;
    Ok(())
}

/// 初始化 Customer 数据库连接
///
/// 用于普通用户业务操作，仅可操作自身数据
async fn init_customer_connection(db_config: &DatabaseConfig) -> InitResult {
    let database = create_connection(db_config)
        .await
        .map_err(|e| -> InitError {
            project_error!("Failed to connect to customer database: {}", e);
            format!("failed to connect to customer database: {e}").into()
        })?;
    global::init_customer_db_pool(database).map_err(|_| -> InitError {
        project_error!("Customer database pool already initialized");
        "customer database pool already initialized".into()
    })?;
    Ok(())
}

/// 初始化 Guest 数据库连接
///
/// 用于访客/匿名用户，仅可访问公开数据
async fn init_guest_connection(db_config: &DatabaseConfig) -> InitResult {
    let database = create_connection(db_config)
        .await
        .map_err(|e| -> InitError {
            project_error!("Failed to connect to guest database: {}", e);
            format!("failed to connect to guest database: {e}").into()
        })?;
    global::init_guest_db_pool(database).map_err(|_| -> InitError {
        project_error!("Guest database pool already initialized");
        "guest database pool already initialized".into()
    })?;
    Ok(())
}

/// 创建数据库连接
///
/// # 参数
/// - `config`: 数据库配置
///
/// # 返回值
/// - `Ok(DatabaseConnection)`: 连接成功
/// - `Err(sea_orm::DbErr)`: 连接失败
async fn create_connection(config: &DatabaseConfig) -> Result<DatabaseConnection, sea_orm::DbErr> {
    let mut database = Database::connect(build_connect_options(config)).await?;
    attach_statement_logging(&mut database);
    Ok(database)
}

/// 初始化多数据库连接
pub async fn init_db_pools() -> InitResult {
    if let Some(databases_instances_config) =
        get_config::<OptionalConfigs<DatabasesInstancesConfig>>().await
        && let Some(databases_instances) = &databases_instances_config.configs
    {
        init_db_pool_connections(Some(databases_instances.clone()))
            .await
            .map_err(InitError::from)?;
    }
    Ok(())
}

pub async fn init_db_pool_connections(
    databases_config: Option<Vec<DatabasesInstancesConfig>>,
) -> Result<(), String> {
    if let Some(dbs) = databases_config {
        for db_config in dbs {
            init_db_connection(&db_config.name, &db_config.database).await?;
        }
    }
    Ok(())
}

async fn init_db_connection(name: &str, db_config: &DatabaseConfig) -> Result<(), String> {
    let opt = build_connect_options(db_config);
    match Database::connect(opt).await {
        Ok(mut db) => {
            attach_statement_logging(&mut db);
            GLOBAL_DB_POOL
                .write()
                .await
                .insert(name.to_string(), Arc::new(db));
            project_info!("Database '{}' initialized", name);
            Ok(())
        },
        Err(e) => {
            let error_msg = format!("Failed to connect to database '{}': {}", name, e);
            project_error!("{}", error_msg);
            Err(error_msg)
        },
    }
}

fn build_connect_options(db_config: &DatabaseConfig) -> ConnectOptions {
    let mut opt = ConnectOptions::new(db_config.url.clone());
    opt.max_connections(db_config.max_connections)
        .min_connections(db_config.min_connections)
        .connect_timeout(Duration::from_secs(db_config.connect_timeout))
        .idle_timeout(Duration::from_secs(db_config.idle_timeout))
        // SQLx 的语句日志只能输出占位符，改由 `attach_statement_logging` 输出带真实参数值的 SQL
        .sqlx_logging(false);
    opt
}

#[allow(dead_code)]
pub async fn get_db_pool_connection(name: &str) -> Option<Arc<DatabaseConnection>> {
    GLOBAL_DB_POOL.read().await.get(name).cloned()
}

#[allow(dead_code)]
pub async fn add_or_update_db_pool_connection(
    name: &str,
    db_config: &DatabaseConfig,
) -> Result<(), String> {
    init_db_connection(name, db_config).await
}

#[allow(dead_code)]
pub async fn remove_db_pool_connection(name: &str) -> Result<(), String> {
    let mut db_pool = GLOBAL_DB_POOL.write().await;
    db_pool
        .remove(name)
        .ok_or_else(|| "Connection not found".to_string())?;
    project_info!("Database connection '{}' removed", name);
    Ok(())
}

#[cfg(test)]
mod tests {
    use log::LevelFilter;
    use server_config::Config;
    use server_global::global::get_config;
    use simple_logger::SimpleLogger;
    use tokio::sync::Mutex;

    use super::*;
    use crate::initialize_config;

    fn setup_logger() {
        let _ = SimpleLogger::new().with_level(LevelFilter::Info).init();
    }

    static INITIALIZED: Mutex<Option<Arc<()>>> = Mutex::const_new(None);

    async fn init() {
        let mut initialized = INITIALIZED.lock().await;
        if initialized.is_none() {
            initialize_config("../resources/application.yaml")
                .await
                .unwrap();
            *initialized = Some(Arc::new(()));
        }
    }

    #[ignore = "requires running PostgreSQL"]
    #[tokio::test]
    async fn test_db_pool_connection() {
        setup_logger();
        init().await;

        let config = get_config::<Config>().await.unwrap().as_ref().clone();
        let result = init_db_pool_connections(config.database_instances).await;
        assert!(
            result.is_ok(),
            "Failed to initialize db_pool connections: {:?}",
            result.err()
        );

        let db_config = DatabaseConfig {
            url: "postgres://postgres:123456@localhost:5432/rust-web-template-backend".to_string(),
            max_connections: 50,
            min_connections: 5,
            connect_timeout: 15,
            idle_timeout: 600,
        };

        let add_result = add_or_update_db_pool_connection("test_connection", &db_config).await;
        assert!(add_result.is_ok(), "Failed to add database connection");

        let connection = get_db_pool_connection("test_connection").await;
        assert!(
            connection.is_some(),
            "Database connection 'test_connection' does not exist"
        );
        println!("Added and retrieved database connection successfully.");

        println!(
            "Current pool size after addition: {}",
            GLOBAL_DB_POOL.read().await.len()
        );

        let remove_result = remove_db_pool_connection("test_connection").await;
        assert!(
            remove_result.is_ok(),
            "Failed to remove database connection"
        );

        let connection_after_removal = get_db_pool_connection("test_connection").await;
        assert!(
            connection_after_removal.is_none(),
            "Database connection 'test_connection' still exists after removal"
        );

        println!(
            "Current pool size after removal: {}",
            GLOBAL_DB_POOL.read().await.len()
        );
    }
}
