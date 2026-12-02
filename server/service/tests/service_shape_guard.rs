//! 服务形态守卫测试：目录签名即形态，防止 port-adapter 术语漂移
//!
//! 约定（见 `docs/src/development/engineering/code-style.md`「服务形态」）：
//! - R1 `*_service/adapters/` 只放端口实现：文件名以 `_adapter.rs` 结尾，
//!   内容同时含 `pub struct` 与 trait 实现；函数形态代码不得混入。
//! - R2 函数形态原语（`sql.rs` / `sql/*.rs`）不得含 `pub trait` 或 trait 实现。
//! - R3 `*_service/ports.rs` 里的 `pub trait` 名必须以 `Port` 结尾。
//! - R4 `*_service/service.rs` 不定义 `create_` 工厂；其中声明的 `T*Service`
//!   契约若本目录内无实现（外部实现契约形态），README 必须写明「外部实现契约」。
//! - R5 工厂（`create_default_*`）一律定义在 `mod.rs`，任何 `service.rs` 不得定义。
//! - R6 每个服务的 README 必须有「形态：」声明行。
//!
//! 扫描对象是两个受众（`src/admin`、`src/app`）下的 `*_service` 目录。
//!
//! 文件遍历方式与 `layering_guard.rs` 保持一致（纯字符串扫描，不引入依赖）。

use std::fs;
use std::path::{Path, PathBuf};

fn read(path: &Path) -> String {
    fs::read_to_string(path).unwrap_or_else(|e| panic!("读取 {} 失败: {e}", path.display()))
}

fn rs_files(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(dir).unwrap_or_else(|e| panic!("读取 {} 失败: {e}", dir.display()))
    {
        let path = entry.expect("读取目录项失败").path();
        if path.is_dir() {
            rs_files(&path, out);
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            out.push(path);
        }
    }
}

fn collect(dir: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    rs_files(dir, &mut out);
    out.sort();
    out
}

/// 是否含 trait 实现头（`impl Trait for Type`；排除 inherent `impl Type {`）
fn has_trait_impl(text: &str) -> bool {
    text.lines().any(|l| {
        l.starts_with("impl")
            && l.split('{')
                .next()
                .unwrap_or("")
                .split_whitespace()
                .any(|w| w == "for")
    })
}

/// 逐行提取 `pub trait <Name>` 的名字
fn pub_trait_names(text: &str) -> Vec<String> {
    text.lines()
        .filter_map(|l| {
            l.strip_prefix("pub trait ")
                .and_then(|rest| rest.split_whitespace().next())
                .map(|n| n.trim_end_matches(':').to_owned())
        })
        .collect()
}

fn implements_trait(text: &str, trait_name: &str) -> bool {
    let needle = format!("{trait_name} for ");
    text.lines()
        .any(|l| l.starts_with("impl") && (l.contains(&needle) || l.ends_with(&needle)))
}

fn defines_create_factory(text: &str) -> bool {
    text.lines()
        .any(|l| l.starts_with("pub fn create_") || l.starts_with("pub async fn create_"))
}

#[test]
fn shared_service_directories_keep_their_shape() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut violations: Vec<String> = Vec::new();

    let mut services: Vec<PathBuf> = Vec::new();
    for audience in ["admin", "app"] {
        let dir = src.join(audience);
        services.extend(
            fs::read_dir(&dir)
                .unwrap_or_else(|e| panic!("读取 {} 失败: {e}", dir.display()))
                .filter_map(|entry| entry.ok().map(|entry| entry.path()))
                .filter(|path| {
                    path.is_dir()
                        && path
                            .file_name()
                            .is_some_and(|name| name.to_string_lossy().ends_with("_service"))
                }),
        );
    }
    services.sort();
    assert!(
        services.len() > 5,
        "未扫描到足够的服务目录: {}",
        services.len()
    );

    for svc in services {
        let name = svc.file_name().unwrap().to_string_lossy().into_owned();
        let readme = svc.join("README.md");
        if !readme.exists() {
            violations.push(format!("{name}: 缺少 README.md"));
            continue;
        }
        let readme_text = read(&readme);
        // R6：README 必须声明形态（先剥离 markdown 粗体标记再匹配）
        if !readme_text.replace("**", "").contains("形态：") {
            violations.push(format!("{name}/README.md: 缺少「形态：」声明行（R6）"));
        }

        // R1：adapters/ 目录只放端口实现
        let adapters = svc.join("adapters");
        if adapters.is_dir() {
            for file in collect(&adapters) {
                let fname = file.file_name().unwrap().to_string_lossy().into_owned();
                if fname == "mod.rs" {
                    continue;
                }
                let text = read(&file);
                if !fname.ends_with("_adapter.rs") {
                    violations.push(format!(
                        "{name}/adapters/{fname}: 文件名不以 _adapter.rs 结尾——函数形态应移入 sql.rs 或 sql/（R1）"
                    ));
                }
                if !text.contains("pub struct") || !has_trait_impl(&text) {
                    violations.push(format!(
                        "{name}/adapters/{fname}: 缺少 `pub struct` + 端口 trait 实现，不是适配器（R1）"
                    ));
                }
            }
        }

        // R2：函数形态文件不得含 trait / trait 实现
        let mut sql_files = Vec::new();
        let root_sql = svc.join("sql.rs");
        if root_sql.exists() {
            sql_files.push(root_sql);
        }
        let sql_dir = svc.join("sql");
        if sql_dir.is_dir() {
            sql_files.extend(
                collect(&sql_dir)
                    .into_iter()
                    .filter(|p| p.file_name().unwrap() != "mod.rs"),
            );
        }
        for file in sql_files {
            let rel = file.strip_prefix(&svc).unwrap().display();
            let text = read(&file);
            if text.contains("\npub trait ") || has_trait_impl(&text) {
                violations.push(format!(
                    "{name}/{rel}: 函数形态文件含 trait 定义或实现，应改为端口+适配器（R2）"
                ));
            }
        }

        // R3：ports.rs 的 pub trait 必须以 Port 结尾
        let ports = svc.join("ports.rs");
        if ports.exists() {
            for t in pub_trait_names(&read(&ports)) {
                if !t.ends_with("Port") {
                    violations.push(format!("{name}/ports.rs: trait `{t}` 不以 Port 结尾（R3）"));
                }
            }
        }

        // R4：service.rs 不放工厂；未本地实现的 T*Service 必须有 README 外部实现契约声明
        let svc_file = svc.join("service.rs");
        if svc_file.exists() {
            let text = read(&svc_file);
            if defines_create_factory(&text) {
                violations.push(format!(
                    "{name}/service.rs: 定义了 create_ 工厂，应移入 mod.rs（R4）"
                ));
            }
            for t in pub_trait_names(&text) {
                if !t.starts_with('T') || !t.ends_with("Service") {
                    continue;
                }
                let implemented = collect(&svc)
                    .into_iter()
                    .any(|f| implements_trait(&read(&f), &t));
                if !implemented && !readme_text.replace("**", "").contains("外部实现契约") {
                    violations.push(format!(
                        "{name}: 契约 `{t}` 在本目录内无实现（外部实现契约形态），README 必须写明（R4）"
                    ));
                }
            }
        }
    }

    assert!(
        violations.is_empty(),
        "服务形态违规：\n{}",
        violations.join("\n")
    );
}

#[test]
fn factories_are_defined_in_mod_rs_not_service_rs() {
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut violations: Vec<String> = Vec::new();
    for file in collect(&manifest.join("src")) {
        if file.file_name().unwrap() != "service.rs" {
            continue;
        }
        let text = read(&file);
        for l in text.lines() {
            if l.starts_with("pub fn create_default")
                || l.starts_with("pub async fn create_default")
            {
                violations.push(format!(
                    "{}: 工厂 `{}` 应定义在模块 mod.rs（R5）",
                    file.strip_prefix(manifest).unwrap().display(),
                    l.split_whitespace()
                        .nth(2)
                        .unwrap_or("?")
                        .trim_start_matches("async")
                        .trim()
                ));
            }
        }
    }
    assert!(
        violations.is_empty(),
        "工厂位置违规：\n{}",
        violations.join("\n")
    );
}
