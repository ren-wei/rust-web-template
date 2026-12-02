//! 生成与后端校验兼容的 argon2id 密码哈希（PHC 字符串）。
//!
//! init.sh 用它为种子管理员生成初始密码；部署期也可手工调用：
//!
//! ```bash
//! GEN_PASSWORD='明文' cargo run -p server-utils --bin gen-password
//! # 或 echo '明文' | cargo run -p server-utils --bin gen-password
//! ```
use std::{
    env,
    io::{self, Read},
};

fn main() {
    let password = match env::var("GEN_PASSWORD") {
        Ok(value) => value,
        Err(_) => {
            let mut buffer = String::new();
            io::stdin()
                .read_to_string(&mut buffer)
                .expect("无法读取 stdin");
            buffer
        },
    };
    let password = password.trim_end_matches(['\r', '\n']);
    if password.is_empty() {
        eprintln!("密码为空：用 GEN_PASSWORD 环境变量或 stdin 传入");
        std::process::exit(1);
    }

    match server_utils::SecureUtil::hash_password(password.as_bytes()) {
        Ok(hash) => println!("{hash}"),
        Err(err) => {
            eprintln!("生成哈希失败：{err}");
            std::process::exit(1);
        },
    }
}
