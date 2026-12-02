use xdb::searcher;

use crate::{InitError, InitResult, project_error, project_info};

pub async fn init_xdb() -> InitResult {
    tokio::task::spawn_blocking(|| {
        searcher::searcher_init(Some("server/resources/ip2region.xdb".to_string()));
    })
    .await
    .map_err(|e| -> InitError {
        project_error!("Failed to initialize XDB: {}", e);
        e.into()
    })?;
    project_info!("XDB initialized successfully");
    Ok(())
}
