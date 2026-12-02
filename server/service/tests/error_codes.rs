//! 错误码守卫测试
//!
//! 约定见 `docs/src/development/engineering/api.md`「错误码」：
//! 1. 业务错误码取 1000-7999，管理后台用 1xxx 段；
//! 2. 同一个码跨错误类型复用只允许"语义完全相同"的场景（例如同一能力在
//!    移动端与 web 公开页两个入口），且必须登记在 [`SHARED_CODES`] 中；
//! 3. 服务 web 公开页（免鉴权）的 admin 侧服务对外暴露客户端错误码，
//!    登记在 [`ADMIN_PUBLIC_SERVICES`] 中。
//!
//! 码值靠 `impl ApiError for XxxError` 的 match 分支维护，没有编译期约束，
//! 因此这里用源码扫描兜底：新增冲突会直接让 `make test` 失败。

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

/// 允许跨错误类型复用的码（语义一致，当前均为同名变体的跨受众镜像）
const SHARED_CODES: &[u16] = &[
    // 后台登录复用 sys_user 的用户语义：账号不存在 / 密码错误 / 账号状态 / 参数不合法
    1501, 1502, 1503, 1598,
];

/// 管理后台错误码段
const ADMIN_SEGMENT: std::ops::RangeInclusive<u16> = 1000..=1999;

/// 服务公开页（免鉴权）的 admin 侧服务（对外使用客户端错误码，属预期例外）
///
/// 模板里没有这类服务：新增时把模块路径（相对 `server/service/src`）登记进来。
const ADMIN_PUBLIC_SERVICES: &[&str] = &[];

/// 业务错误码取值区间
const BUSINESS_CODE_RANGE: std::ops::RangeInclusive<u16> = 1000..=7999;

/// 码值由**外部协议**规定的模块：不参与本仓库的码段分配
///
/// 如果某个模块的码值由对接方定死（协议文档、对端按码分支），把它登记在这里，
/// 并为它写清出处；模板默认没有这种模块。
const PROTOCOL_CODE_MODULES: &[&str] = &[];

/// 单个 match 分支：错误码与变体名
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
struct CodeEntry {
    code: u16,
    module: String,
    variant: String,
}

/// 递归收集 src 下的所有 Rust 源文件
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

/// 从 `errors.rs` 源码中解析出 `变体 => 错误码` 分支
fn parse_codes(module: &str, source: &str) -> Vec<(u16, String)> {
    let mut codes = Vec::new();

    for line in source.lines() {
        let Some((pattern, code)) = line.split_once("=>") else {
            continue;
        };

        let code = code.trim().trim_end_matches(',');
        let Ok(code) = code.parse::<u16>() else {
            continue;
        };

        // 变体名形如 `XxxError::Variant`、`Self::Variant(_)`、`Variant { .. }`
        let variant = pattern
            .trim()
            .trim_start_matches('|')
            .rsplit("::")
            .next()
            .unwrap_or(pattern)
            .split(['(', '{'])
            .next()
            .unwrap_or(pattern)
            .trim()
            .to_string();

        if variant.is_empty() {
            continue;
        }

        codes.push((code, variant));
    }

    codes
        .into_iter()
        .map(|(code, variant)| (code, format!("{module}::{variant}")))
        .collect()
}

/// 扫描全部 errors.rs，返回按码聚合的条目
fn collect_entries() -> BTreeMap<u16, BTreeSet<CodeEntry>> {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = Vec::new();
    rust_sources(&src, &mut files);

    let mut entries: BTreeMap<u16, BTreeSet<CodeEntry>> = BTreeMap::new();
    let mut scanned = 0;

    for path in files {
        if path.file_name().is_none_or(|name| name != "errors.rs") {
            continue;
        }

        let relative = path.strip_prefix(&src).unwrap_or(&path);
        let module = relative
            .parent()
            .map(|parent| parent.to_string_lossy().replace('\\', "/"))
            .unwrap_or_default();
        let source = fs::read_to_string(&path).expect("读取 errors.rs 失败");

        if PROTOCOL_CODE_MODULES.contains(&module.as_str()) {
            continue;
        }

        for (code, variant) in parse_codes(&module, &source) {
            scanned += 1;
            let (code_module, variant_name) = variant
                .rsplit_once("::")
                .map(|(module, variant)| (module.to_string(), variant.to_string()))
                .expect("变体名应带模块前缀");

            entries.entry(code).or_default().insert(CodeEntry {
                code,
                module: code_module,
                variant: variant_name,
            });
        }
    }

    assert!(scanned > 50, "解析到的错误码分支过少: {scanned}");
    entries
}

#[test]
fn codes_are_unique_within_business_range() {
    let entries = collect_entries();

    let out_of_range: Vec<String> = entries
        .keys()
        .filter(|code| !BUSINESS_CODE_RANGE.contains(code))
        .map(|code| code.to_string())
        .collect();
    assert!(
        out_of_range.is_empty(),
        "以下错误码不在 {BUSINESS_CODE_RANGE:?} 区间: {}",
        out_of_range.join(", ")
    );
}

#[test]
fn duplicated_codes_must_be_declared() {
    let entries = collect_entries();
    let declared: BTreeSet<u16> = SHARED_CODES.iter().copied().collect();

    let duplicated: BTreeSet<u16> = entries
        .iter()
        .filter(|(_, entries)| entries.len() > 1)
        .map(|(code, _)| *code)
        .collect();

    let undeclared: Vec<String> = duplicated
        .difference(&declared)
        .map(|code| {
            let modules: Vec<&str> = entries[code]
                .iter()
                .map(|entry| entry.module.as_str())
                .collect();
            format!("{code} 被以下模块复用: {}", modules.join(", "))
        })
        .collect();
    assert!(
        undeclared.is_empty(),
        "发现未登记的重复错误码：\n{}",
        undeclared.join("\n")
    );

    // 登记表要保持诚实：不再重复的码应从清单中移除
    let stale: Vec<String> = declared
        .difference(&duplicated)
        .map(|code| code.to_string())
        .collect();
    assert!(
        stale.is_empty(),
        "以下码已不再重复，请从 SHARED_CODES 移除: {}",
        stale.join(", ")
    );
}

#[test]
fn admin_services_stay_in_admin_segment() {
    let entries = collect_entries();

    let violations: Vec<String> = entries
        .iter()
        .flat_map(|(code, entries)| {
            entries
                .iter()
                .filter(|entry| entry.module.starts_with("admin/"))
                .filter(|_| !ADMIN_SEGMENT.contains(code))
                .filter(|entry| !ADMIN_PUBLIC_SERVICES.contains(&entry.module.as_str()))
                .map(|entry| format!("{}::{} 使用 {}", entry.module, entry.variant, entry.code))
        })
        .collect();

    assert!(
        violations.is_empty(),
        "管理后台服务应使用 1xxx 错误码段：\n{}",
        violations.join("\n")
    );
}
