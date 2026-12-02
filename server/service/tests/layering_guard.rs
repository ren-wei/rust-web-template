//! 受众分层守卫测试
//!
//! 约定（见 `docs/src/development/engineering/code-style.md`「依赖注入最佳实践」）：
//! - `admin`、`app` 是平级受众，任何一侧都不得 import 另一侧；
//! - 跨受众共享层（`helper/`、`notification/`）不得依赖任一受众；
//! - 受众只能单向依赖共享服务，禁止反向依赖。
//!
//! 违反时编译器未必报错（例如只借用一个类型别名），但会把两个受众焊死在一起，
//! 让错误码分段、RLS 会话配置与独立演进同时失效，因此用测试兜底。
//! 文件遍历方式与 `rls_guard.rs` 保持一致。

use std::fs;
use std::path::{Path, PathBuf};

/// 受众人群的目录前缀
const ADMIN_DIR: &str = "src/admin/";
const APP_DIR: &str = "src/app/";

/// 跨受众共享层（目录或单文件）
///
/// 新增共享模块时把它登记在这里，守卫才会覆盖到。`src/shared/` 目前不存在，
/// 出现第一个跨受众服务时按约定建目录即可，无需改这里。
const SHARED_PATHS: [&str; 3] = ["src/helper/", "src/notification/", "src/shared/"];

/// 受众模块路径前缀
const AUDIENCE_PREFIXES: [&str; 2] = ["crate::admin", "crate::app"];

/// 递归收集 `src` 下的所有 Rust 源文件
fn rust_sources(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(dir).unwrap_or_else(|e| panic!("读取 {} 失败: {e}", dir.display()))
    {
        let path = entry.expect("读取目录项失败").path();
        if path.is_dir() {
            rust_sources(&path, out);
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            out.push(path);
        }
    }
}

/// 相对 `src/` 的文件路径下，禁止出现的模块前缀
fn forbidden_prefixes(relative: &str) -> Vec<&'static str> {
    let mut forbidden = Vec::new();

    if relative.starts_with(ADMIN_DIR) {
        forbidden.push("crate::app");
    }
    if relative.starts_with(APP_DIR) {
        forbidden.push("crate::admin");
    }
    if SHARED_PATHS.iter().any(|path| relative.starts_with(path)) {
        forbidden.extend(AUDIENCE_PREFIXES);
    }

    forbidden
}

/// 去掉整行注释：注释里引用另一侧的文档链接是允许的，代码引用不允许
fn code_lines(source: &str) -> impl Iterator<Item = (usize, &str)> {
    source
        .lines()
        .enumerate()
        .map(|(index, line)| (index + 1, line.trim_start()))
        .filter(|(_, line)| !line.starts_with("//"))
}

/// 检查单个文件是否违反分层约定，返回违规说明
fn find_violation(relative: &str, source: &str) -> Option<String> {
    let forbidden = forbidden_prefixes(relative);
    if forbidden.is_empty() {
        return None;
    }

    code_lines(source).find_map(|(line_no, line)| {
        let hit = forbidden
            .iter()
            .find(|prefix| line.contains(**prefix))?
            .to_string();
        Some(format!(
            "{relative}:{line_no} 引用了 {hit}：{}",
            line.trim()
        ))
    })
}

/// 收集 `src` 下所有源文件及其相对路径
fn scan_sources() -> Vec<(String, String)> {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = Vec::new();
    rust_sources(&src, &mut files);
    assert!(
        files.len() > 60,
        "扫描到的源文件数量异常: {}，守卫测试可能已失效",
        files.len()
    );

    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    files
        .into_iter()
        .map(|path| {
            let relative = path
                .strip_prefix(root)
                .unwrap_or(&path)
                .display()
                .to_string();
            let source = fs::read_to_string(&path).expect("读取源文件失败");
            (relative, source)
        })
        .collect()
}

/// 断言给定目录前缀下没有任何违规
fn violations_in(prefix: &str) -> Vec<String> {
    let sources = scan_sources();
    let matched: Vec<&(String, String)> = sources
        .iter()
        .filter(|(relative, _)| relative.starts_with(prefix))
        .collect();
    assert!(
        !matched.is_empty(),
        "{prefix} 下没有扫描到源文件，守卫测试可能已失效"
    );

    matched
        .into_iter()
        .filter_map(|(relative, source)| find_violation(relative, source))
        .collect()
}

#[test]
fn admin_must_not_depend_on_app() {
    let violations = violations_in(ADMIN_DIR);
    assert!(
        violations.is_empty(),
        "admin 侧不得依赖 app 受众：\n{}",
        violations.join("\n")
    );
}

#[test]
fn app_must_not_depend_on_admin() {
    let violations = violations_in(APP_DIR);
    assert!(
        violations.is_empty(),
        "app 侧不得依赖 admin 受众：\n{}",
        violations.join("\n")
    );
}

#[test]
fn shared_layers_must_not_depend_on_audiences() {
    let mut violations = Vec::new();
    let mut scanned = 0_usize;
    for path in SHARED_PATHS {
        let source = read_shared_source(path);
        if source.is_empty() {
            continue;
        }
        scanned += 1;
        violations.extend(find_violation(path, &source));
    }

    assert!(
        scanned > 0,
        "SHARED_PATHS 里没有任何存在的共享层，守卫测试可能已失效"
    );
    assert!(
        violations.is_empty(),
        "helper / notification / shared 属共享层，不得依赖任一受众：\n{}",
        violations.join("\n")
    );
}

/// 读取共享层源码：目录则拼接其中所有文件
fn read_shared_source(path: &str) -> String {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let target = root.join(path);

    // 登记了但尚未创建的目录属预留位，跳过即可
    if !target.exists() {
        return String::new();
    }
    if target.is_file() {
        return fs::read_to_string(&target).expect("读取源文件失败");
    }

    let mut files = Vec::new();
    rust_sources(&target, &mut files);
    files
        .iter()
        .map(|file| fs::read_to_string(file).expect("读取源文件失败"))
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn guard_detects_cross_audience_import() {
    let admin_leak = "use crate::app::order_service::TOrderService;";
    assert!(find_violation("src/admin/demo_service/service.rs", admin_leak).is_some());

    let app_leak = "pub use crate::admin::sys_user_service::TSysUserService;";
    assert!(find_violation("src/app/demo_service/mod.rs", app_leak).is_some());

    let shared_leak = "use crate::admin::sys_user_service::SysUserRepositoryPort;";
    assert!(find_violation("src/helper/db_helper.rs", shared_leak).is_some());

    // 注释中的文档引用不算违规
    assert!(
        find_violation(
            "src/helper/db_helper.rs",
            "// 参见 crate::admin::demo_service\n"
        )
        .is_none()
    );
    assert!(
        find_violation(
            "src/app/demo_service/service.rs",
            "//! 参见 crate::admin::demo_service 的说明\n",
        )
        .is_none()
    );
}
