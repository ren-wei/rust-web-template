//! SecureUtil 密码服务适配器

use server_utils::SecureUtil;

use crate::app::auth_service::ports::PasswordServicePort;

/// SecureUtil 密码服务适配器
#[derive(Clone)]
pub struct SecureUtilPasswordAdapter;

impl SecureUtilPasswordAdapter {
    pub fn new() -> Self {
        Self
    }
}

impl PasswordServicePort for SecureUtilPasswordAdapter {
    fn hash_password(
        &self,
        password: &[u8],
    ) -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
        SecureUtil::hash_password(password).map_err(|e| {
            // e is Box<dyn std::error::Error>, convert to Box<dyn std::error::Error + Send + Sync>
            let error_string = e.to_string();
            Box::new(std::io::Error::other(error_string))
                as Box<dyn std::error::Error + Send + Sync>
        })
    }

    fn verify_password(
        &self,
        password: &[u8],
        hash: &str,
    ) -> Result<bool, Box<dyn std::error::Error + Send + Sync>> {
        SecureUtil::verify_password(password, hash).map_err(|e| {
            let error_string = e.to_string();
            Box::new(std::io::Error::other(error_string))
                as Box<dyn std::error::Error + Send + Sync>
        })
    }
}

impl Default for SecureUtilPasswordAdapter {
    fn default() -> Self {
        Self::new()
    }
}
