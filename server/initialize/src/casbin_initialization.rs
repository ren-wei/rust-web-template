use std::error::Error;

use axum_casbin::CasbinAxumLayer;
use casbin::DefaultModel;
use sea_orm::{ConnectOptions, Database};
use sea_orm_adapter::SeaOrmAdapter;

use crate::{project_info, sql_logging_init::attach_statement_logging};

pub async fn initialize_casbin(
    model_path: &str,
    db_url: &str,
) -> Result<CasbinAxumLayer, Box<dyn Error>> {
    project_info!("Initializing Casbin with model: {}", model_path);
    let model = DefaultModel::from_file(model_path).await?;
    // 与其他连接一致：关闭 SQLx 的占位符日志，改由 `attach_statement_logging` 输出带值的 SQL
    let mut options = ConnectOptions::new(db_url.to_owned());
    options.sqlx_logging(false);
    let mut db = Database::connect(options).await?;
    attach_statement_logging(&mut db);
    let adapter = SeaOrmAdapter::new(db).await?;

    let casbin_axum_layer = CasbinAxumLayer::new(model, adapter).await?;
    project_info!("Casbin initialization completed successfully");
    Ok(casbin_axum_layer)
}
