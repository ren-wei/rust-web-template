use server_global::{project_error, project_info};
use server_service::admin::{TAccessKeyService, create_default_access_key_service};

use crate::{InitError, InitResult};

pub async fn initialize_access_key() -> InitResult {
    let access_key_service = create_default_access_key_service();

    access_key_service
        .initialize_access_key()
        .await
        .map_err(|e| -> InitError {
            project_error!("Failed to initialize access key: {}", e);
            e.into()
        })?;

    project_info!("Access key initialization completed successfully");
    Ok(())
}
