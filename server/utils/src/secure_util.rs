use std::error::Error;

use argon2::{
    Argon2, PasswordHash, PasswordHasher, PasswordVerifier,
    password_hash::{Error as PasswordHashError, SaltString, rand_core::OsRng},
};
use lazy_static::lazy_static;

lazy_static! {
    static ref ARGON2: Argon2<'static> = Argon2::default();
}

pub struct SecureUtil;

impl SecureUtil {
    pub fn hash_password(password: &[u8]) -> Result<String, Box<dyn Error>> {
        let salt = SaltString::generate(&mut OsRng);
        let password_hash = ARGON2.hash_password(password, &salt)?.to_string();
        Ok(password_hash)
    }

    pub fn verify_password(password: &[u8], password_hash: &str) -> Result<bool, Box<dyn Error>> {
        let parsed_hash = PasswordHash::new(password_hash)?;

        match ARGON2.verify_password(password, &parsed_hash) {
            Ok(_) => Ok(true),
            // 密码不匹配是正常的校验结果，不是校验异常；分开返回才能让调用方区分
            // 「密码错误」与「哈希无法解析 / 算法不匹配」这类真正的错误
            Err(PasswordHashError::Password) => Ok(false),
            Err(e) => Err(Box::new(e)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_password_hash_and_verification() {
        let password = b"example_password";
        let password_hash = SecureUtil::hash_password(password)
            .expect("Failed to hash password, check the input and environment setup");

        assert!(
            SecureUtil::verify_password(password, &password_hash).is_ok(),
            "Password verification should succeed for the correct password"
        );

        let wrong_password = b"wrong_password";
        assert!(
            !SecureUtil::verify_password(wrong_password, &password_hash)
                .expect("密码不匹配应是 Ok(false)，而不是错误"),
            "Password verification should report a mismatch for the wrong password"
        );

        assert!(
            SecureUtil::verify_password(password, "not-a-password-hash").is_err(),
            "无法解析的哈希才应返回错误"
        );
    }

    #[test]
    fn test_print_hashed_password() {
        let password = b"123456";
        let password_hash = SecureUtil::hash_password(password)
            .expect("Failed to hash password, check the input and environment setup");

        println!("Hashed password for '123456': {}", password_hash);
    }
}
