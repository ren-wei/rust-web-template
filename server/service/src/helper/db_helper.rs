use std::{fmt::Display, sync::Arc};

use sea_orm::{
    ColumnTrait, ConnectionTrait, DatabaseConnection, DatabaseTransaction, DbErr, Statement,
    TransactionTrait, Value, sea_query::SimpleExpr,
};
use server_global::{
    global::{self, GLOBAL_DB_POOL},
    project_error,
};

/// 获取 Admin 数据库连接
///
/// 用于后台管理系统，拥有业务全表读写权限
///
/// # 返回值
/// - `Ok(&'static DatabaseConnection)`: 连接成功
/// - `Err(DbErr)`: 连接失败或数据库未初始化
///
/// # 示例
/// ```rust,no_run
/// use server_service::db_helper;
///
/// async fn example() -> Result<(), Box<dyn std::error::Error>> {
///     let db = db_helper::get_admin_db_connection().await?;
///     // 使用 db 进行数据库操作
///     Ok(())
/// }
/// ```
pub async fn get_admin_db_connection() -> Result<&'static DatabaseConnection, DbErr> {
    match global::get_admin_db() {
        Some(db) => Ok(db),
        None => Err(DbErr::Conn(sea_orm::RuntimeErr::Internal(String::from(
            "Admin database not initialized",
        )))),
    }
}

/// 获取 Customer 数据库连接
///
/// 用于普通用户业务操作，仅可操作自身数据
///
/// # 返回值
/// - `Ok(&'static DatabaseConnection)`: 连接成功
/// - `Err(DbErr)`: 连接失败或数据库未初始化
///
/// # 示例
/// ```rust,no_run
/// use server_service::db_helper;
///
/// async fn example() -> Result<(), Box<dyn std::error::Error>> {
///     let db = db_helper::get_customer_db_connection().await?;
///     // 使用 db 进行数据库操作
///     Ok(())
/// }
/// ```
pub async fn get_customer_db_connection() -> Result<&'static DatabaseConnection, DbErr> {
    match global::get_customer_db() {
        Some(db) => Ok(db),
        None => Err(DbErr::Conn(sea_orm::RuntimeErr::Internal(String::from(
            "Customer database not initialized",
        )))),
    }
}

/// 获取 Guest 数据库连接
///
/// 用于访客/匿名用户，仅可访问公开数据
///
/// # 返回值
/// - `Ok(&'static DatabaseConnection)`: 连接成功
/// - `Err(DbErr)`: 连接失败或数据库未初始化
///
/// # 示例
/// ```rust,no_run
/// use server_service::db_helper;
///
/// async fn example() -> Result<(), Box<dyn std::error::Error>> {
///     let db = db_helper::get_guest_db_connection().await?;
///     // 使用 db 进行数据库操作
///     Ok(())
/// }
/// ```
pub async fn get_guest_db_connection() -> Result<&'static DatabaseConnection, DbErr> {
    match global::get_guest_db() {
        Some(db) => Ok(db),
        None => Err(DbErr::Conn(sea_orm::RuntimeErr::Internal(String::from(
            "Guest database not initialized",
        )))),
    }
}

/// 获取命名数据库连接
pub async fn get_named_connection(name: &str) -> Result<Arc<DatabaseConnection>, DbErr> {
    let pools = GLOBAL_DB_POOL.read().await;
    let db = pools
        .get(name)
        .ok_or(DbErr::Custom("数据库连接池未找到".to_string()))?;
    Ok((*db).clone())
}

/// 执行需要 RLS 数据保护的数据库操作
/// - 不能在事务中调用，如需在事务中执行，使用 `set_current_user_id` 代替
pub async fn exec_with_current_config<T>(
    db: &DatabaseConnection,
    config: CurrentConfig,
    exec: impl AsyncFnOnce(&DatabaseTransaction) -> Result<T, DbErr>,
) -> Result<T, DbErr> {
    let txn = db.begin().await?;
    set_current_config(&txn, config).await?;
    let result = exec(&txn).await;
    match result {
        Ok(r) => {
            txn.commit().await?;
            Ok(r)
        },
        Err(e) => {
            project_error!("{:?}", e);
            Err(e)
        },
    }
}

/// 同 [`exec_with_current_config`]，但允许闭包返回业务错误类型。
///
/// 事务内的 SQL 错误由 `E: From<DbErr>` 转成业务错误；闭包返回 `Err` 时
/// 事务随连接释放回滚。
pub async fn exec_with_current_config_result<T, E>(
    db: &DatabaseConnection,
    config: CurrentConfig,
    exec: impl AsyncFnOnce(&DatabaseTransaction) -> Result<T, E>,
) -> Result<T, E>
where
    E: From<DbErr> + std::fmt::Debug,
{
    let txn = db.begin().await.map_err(E::from)?;
    set_current_config(&txn, config).await.map_err(E::from)?;
    match exec(&txn).await {
        Ok(r) => {
            txn.commit().await.map_err(E::from)?;
            Ok(r)
        },
        Err(e) => {
            project_error!("{:?}", e);
            Err(e)
        },
    }
}

/// 设置当前配置
/// 访问受 RLS 数据时保护时必须调用
/// - 必须在事务中调用
pub async fn set_current_config(
    db: &impl ConnectionTrait,
    config: CurrentConfig,
) -> Result<(), DbErr> {
    for statement in config.set_local_statements() {
        db.execute(Statement::from_string(
            sea_orm::DatabaseBackend::Postgres,
            statement,
        ))
        .await?;
    }
    Ok(())
}

#[derive(Debug, Clone)]
pub enum CurrentConfig {
    /// 已登录的前台用户：RLS 策略按 `app.current_user_id` 认行
    Customer { user_id: i32 },
}

/// 给带 RLS 的新表加作用域时，在这里补一个变体：`set_local_statements` 负责发
/// `SET LOCAL app.*`，`Display` 负责日志里能看出设了什么，`roles.sql` 的策略读同一个 GUC。
/// 三个函数必须一起改，漏掉 `Display` 会在编译期报错。
impl CurrentConfig {
    fn set_local_statements(&self) -> Vec<String> {
        match self {
            CurrentConfig::Customer { user_id: id } => {
                vec![format!("SET LOCAL app.current_user_id = {}", id)]
            },
        }
    }
}

impl Display for CurrentConfig {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CurrentConfig::Customer { user_id: id } => write!(f, "app.current_user_id = {}", id),
        }
    }
}

pub trait FilterHelper: ColumnTrait {
    fn eq_opt<T>(self, value: Option<T>) -> SimpleExpr
    where
        T: Into<Value>;

    fn ne_opt<T>(self, value: Option<T>) -> SimpleExpr
    where
        T: Into<Value>;
}

impl<C: ColumnTrait> FilterHelper for C {
    /// Option<T> 的等值判断
    ///
    /// - Some(v) → column = v
    /// - None    → column IS NULL
    fn eq_opt<T>(self, value: Option<T>) -> SimpleExpr
    where
        T: Into<Value>,
    {
        match value {
            Some(v) => self.eq(v),
            None => self.is_null(),
        }
    }

    /// Option<T> 的不等于判断
    fn ne_opt<T>(self, value: Option<T>) -> SimpleExpr
    where
        T: Into<Value>,
    {
        match value {
            Some(v) => self.ne(v),
            None => self.is_not_null(),
        }
    }
}
