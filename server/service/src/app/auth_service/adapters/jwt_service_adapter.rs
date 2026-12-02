//! JwtUtils JWT 服务适配器

use async_trait::async_trait;
use server_core::web::{auth::Claims, jwt::JwtUtils};

use crate::app::auth_service::ports::JwtServicePort;

/// JwtUtils JWT 服务适配器
#[derive(Clone)]
pub struct JwtUtilsAdapter;

impl JwtUtilsAdapter {
    pub fn new() -> Self {
        Self
    }
}

#[async_trait]
impl JwtServicePort for JwtUtilsAdapter {
    async fn generate_token(
        &self,
        user_id: &str,
        audience: &str,
        username: &str,
        roles: Vec<String>,
        domain: &str,
    ) -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
        let claims = Claims::new(
            user_id.to_string(),
            audience.to_string(),
            username.to_string(),
            roles,
            domain.to_string(),
            None,
        );

        JwtUtils::generate_token(&claims).await.map_err(|e| {
            Box::new(std::io::Error::other(e.to_string()))
                as Box<dyn std::error::Error + Send + Sync>
        })
    }
}

impl Default for JwtUtilsAdapter {
    fn default() -> Self {
        Self::new()
    }
}
