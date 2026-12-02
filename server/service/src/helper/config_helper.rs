use std::sync::Arc;

use server_config::JwtConfig;
use server_core::web::jwt::JwtError;
use server_global::global;

/// 获取 JWT 配置
pub async fn get_jwt_config() -> Result<Arc<JwtConfig>, JwtError> {
    global::get_config::<JwtConfig>()
        .await
        .ok_or(JwtError::ConfigNotInitialized)
}
