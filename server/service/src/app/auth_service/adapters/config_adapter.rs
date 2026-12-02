//! 全局配置适配器

use async_trait::async_trait;
use server_config::JwtConfig;
use server_config::model::{RegistrationConfig, VerificationConfig};
use server_core::web::jwt::JwtError;
use server_global::global;
use std::sync::Arc;

use crate::{
    app::{
        AppAuthError, AppVerificationError, auth_service::ports::ConfigPort,
        get_verification_config,
    },
    helper::config_helper,
};

/// 全局配置适配器
#[derive(Clone)]
pub struct GlobalConfigAdapter;

impl GlobalConfigAdapter {
    pub fn new() -> Self {
        Self
    }
}

#[async_trait]
impl ConfigPort for GlobalConfigAdapter {
    async fn get_jwt_config(&self) -> Result<Arc<JwtConfig>, JwtError> {
        config_helper::get_jwt_config().await
    }

    async fn get_verification_config(
        &self,
    ) -> Result<Arc<VerificationConfig>, AppVerificationError> {
        Ok(get_verification_config().await?)
    }

    async fn get_registration_config(&self) -> Result<Arc<RegistrationConfig>, AppAuthError> {
        Ok(global::get_config::<RegistrationConfig>()
            .await
            .unwrap_or_default())
    }
}

impl Default for GlobalConfigAdapter {
    fn default() -> Self {
        Self::new()
    }
}
