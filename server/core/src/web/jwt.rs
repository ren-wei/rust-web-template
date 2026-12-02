use std::{error::Error, fmt};

use chrono::{Duration, Utc};
use jsonwebtoken::{Header, TokenData, decode, encode};
use ring::digest::{Context as DigestContext, SHA256};
use server_config::JwtConfig;
use server_global::global;
use ulid::Ulid;

use crate::web::auth::Claims;

// pub static KEYS: Lazy<Arc<Mutex<Keys>>> = Lazy::new(|| {
//     let config = global::get_config::<JwtConfig>()
//         .expect("[rust-web-template] >>>>>> [server-core] Failed to load JWT
// config");     Arc::new(Mutex::new(Keys::new(config.jwt_secret.as_bytes())))
// });
//
// pub static VALIDATION: Lazy<Arc<Mutex<Validation>>> = Lazy::new(|| {
//     let config = global::get_config::<JwtConfig>()
//         .expect("[rust-web-template] >>>>>> [server-core] Failed to load JWT
// config");     let mut validation = Validation::default();
//     validation.leeway = 60;
//     validation.set_issuer(&[config.issuer.clone()]);
//     Arc::new(Mutex::new(validation))
// });

#[derive(Debug)]
pub enum JwtError {
    ConfigNotInitialized,
    KeysNotInitialized,
    ValidationNotInitialized,
    TokenCreationError(String),
    TokenValidationError(String),
}

impl fmt::Display for JwtError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            JwtError::ConfigNotInitialized => write!(f, "JWT configuration not initialized"),
            JwtError::KeysNotInitialized => write!(f, "Keys not initialized"),
            JwtError::ValidationNotInitialized => write!(f, "Validation not initialized"),
            JwtError::TokenCreationError(err) => write!(f, "Token creation error: {}", err),
            JwtError::TokenValidationError(err) if err.contains("ExpiredSignature") => {
                write!(f, "登录已失效，请重新登录")
            },
            JwtError::TokenValidationError(err) => write!(f, "Token validation error: {}", err),
        }
    }
}

impl Error for JwtError {}

pub struct JwtUtils;

/// Token 在 Redis 里的稳定指纹。
///
/// 必须基于完整 token 生成。JWT 的 header 对同一算法是固定的，取前若干字符会让
/// 所有 HS256 token 共享同一个黑名单键：只要注销过任意一个 token，新登录的 token
/// 也会被判定为已注销。写入、注销和鉴权中间件必须共用这一个函数。
pub fn token_storage_fingerprint(token: &str) -> String {
    let mut context = DigestContext::new(&SHA256);
    context.update(token.as_bytes());
    hex::encode(context.finish().as_ref())
}

/// 访问令牌黑名单键
pub fn token_blacklist_key(token: &str) -> String {
    format!("token_blacklist:{}", token_storage_fingerprint(token))
}

impl JwtUtils {
    pub async fn generate_token(claims: &Claims) -> Result<String, JwtError> {
        let keys_arc = global::KEYS.get().ok_or(JwtError::KeysNotInitialized)?;

        let keys = keys_arc.lock().await;

        let mut claims_clone = claims.clone();

        let now = Utc::now();
        let timestamp = now.timestamp() as usize;
        let jwt_config = global::get_config::<JwtConfig>().await.unwrap();
        claims_clone.set_exp((now + Duration::seconds(jwt_config.expire)).timestamp() as usize);
        claims_clone.set_iss(jwt_config.issuer.to_string());
        claims_clone.set_iat(timestamp);
        claims_clone.set_nbf(timestamp);
        claims_clone.set_jti(Ulid::new().to_string());

        let token = encode(&Header::default(), &claims_clone, &keys.encoding)
            .map_err(|e| JwtError::TokenCreationError(e.to_string()));

        if let Ok(ref tok) = token {
            global::send_string_event(tok.clone());
        }

        token
    }

    pub async fn validate_token(
        token: &str,
        audience: &str,
    ) -> Result<TokenData<Claims>, JwtError> {
        let keys_arc = global::KEYS.get().ok_or(JwtError::KeysNotInitialized)?;

        let keys = keys_arc.lock().await;
        let validation_arc = global::VALIDATION
            .get()
            .ok_or(JwtError::ValidationNotInitialized)?;
        let validation = validation_arc.lock().await;

        let mut validation_clone = validation.clone();
        validation_clone.set_audience(&[audience.to_string()]);
        decode::<Claims>(token, &keys.decoding, &validation_clone)
            .map_err(|e| JwtError::TokenValidationError(e.to_string()))
    }
}

#[cfg(test)]
mod tests {
    use super::token_storage_fingerprint;

    #[test]
    fn token_fingerprint_uses_entire_token() {
        let first = "eyJ0eXAiOiJKV1QiLCJhbGciOiJIUzI1NiJ9.payload-one.signature-one";
        let second = "eyJ0eXAiOiJKV1QiLCJhbGciOiJIUzI1NiJ9.payload-two.signature-two";

        assert_ne!(
            token_storage_fingerprint(first),
            token_storage_fingerprint(second),
            "仅 header 相同的不同 token 不能共享黑名单指纹"
        );
    }

    #[test]
    fn token_fingerprint_is_stable() {
        let token = "eyJ0eXAiOiJKV1QiLCJhbGciOiJIUzI1NiJ9.payload.signature";

        assert_eq!(
            token_storage_fingerprint(token),
            token_storage_fingerprint(token)
        );
    }
}
