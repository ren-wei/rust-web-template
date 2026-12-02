//! 分层与依赖方向守卫。
//!
//! 这些测试扫描源码而不是检查运行时行为：一旦有人重新引入组合根、根级仓储，
//! 或让 `admin` / `app` 与 `helper` / `notification` 互相依赖，测试立即失败。

use std::fs;
use std::path::{Path, PathBuf};

const SERVICE_SRC: &str = "../service/src";

fn rust_files(dir: &Path) -> Vec<PathBuf> {
    let mut files = Vec::new();
    collect_rust_files(dir, &mut files);
    files
}

fn collect_rust_files(dir: &Path, files: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect_rust_files(&path, files);
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            files.push(path);
        }
    }
}

fn offending_lines(root: &str, needles: &[&str]) -> Vec<String> {
    let base = Path::new(SERVICE_SRC).join(root);
    let mut offenders = Vec::new();
    for file in rust_files(&base) {
        let source = fs::read_to_string(&file).expect("read rust source");
        for (idx, line) in source.lines().enumerate() {
            let code = line.trim();
            if code.starts_with("//") {
                continue;
            }
            if needles.iter().any(|needle| line.contains(needle)) {
                offenders.push(format!("{}:{}: {}", file.display(), idx + 1, code));
            }
        }
    }
    offenders
}

#[test]
fn audiences_do_not_import_each_other() {
    let cases = [
        ("admin", &["crate::app::"][..]),
        ("app", &["crate::admin::"][..]),
    ];

    let mut offenders = Vec::new();
    for (root, needles) in cases {
        offenders.extend(offending_lines(root, needles));
    }

    assert!(
        offenders.is_empty(),
        "admin / app 必须平级，禁止互相导入：\n{}",
        offenders.join("\n")
    );
}

#[test]
fn shared_modules_do_not_import_audiences() {
    let mut offenders = Vec::new();
    for root in ["helper", "notification"] {
        offenders.extend(offending_lines(root, &["crate::admin::", "crate::app::"]));
    }
    assert!(
        offenders.is_empty(),
        "helper / notification 只能被受众依赖，不能反向依赖受众：\n{}",
        offenders.join("\n")
    );
}

#[test]
fn composition_root_and_root_repository_are_gone() {
    let base = Path::new(SERVICE_SRC);
    assert!(
        !base.join("composition.rs").exists(),
        "不要再引入全局组合根 composition.rs"
    );
    assert!(
        !base.join("repository").exists(),
        "不要再引入根级 repository 模块"
    );

    let offenders = offending_lines(
        "",
        &["crate::composition", "crate::repository", "crate::ports::"],
    );
    assert!(
        offenders.is_empty(),
        "组合根、根级仓储和根级 ports 已移除，请改用具体 service / shared service：\n{}",
        offenders.join("\n")
    );
}

/// handler 确实按具体类型取用服务；若改成 `dyn`，需要同时调整注入方式。
#[test]
fn app_handlers_expect_concrete_service() {
    let source = fs::read_to_string("../api/src/app/auth_api.rs").expect("读取 auth_api.rs 失败");

    assert!(
        source.contains("Extension<Arc<AppAuthService>>"),
        "app handler 的 Extension 类型变了，请同步更新本守卫测试"
    );
}
