#!/usr/bin/env bash
#
# 全仓版本号递增：后端 Rust workspace 与前端 pnpm 包共用一个版本号，
# 用法与语义对齐 npm version —— 改版本号 → 同步 lock → 提交 + 打标签。
# 默认动作就是提交 + 打标签：提交信息是版本号本身（不带 v），标签是 v<版本>，
# 例如 kind=minor 走完 0.1.1 → 0.2.0，提交 0.2.0，打标签 v0.2.0。
#
# 用法：bash scripts/version.sh <kind> [选项]
#
# 递增规则（与 node-semver 的 inc 一致，即 npm version 的行为）
#   major       0.1.1 → 1.0.0          premajor    0.1.1 → 1.0.0-0
#   minor       0.1.1 → 0.2.0          preminor    0.1.1 → 0.2.0-0
#   patch       0.1.1 → 0.1.2          prepatch    0.1.1 → 0.1.2-0
#   prerelease  0.1.1 → 0.1.2-0；已经是预发布时只递增最后一段数字（0.1.2-0 → 0.1.2-1）
#   已经是预发布时再走 major / minor / patch，先摘掉预发布段（0.1.2-0 --patch--> 0.1.2）
#
#  预发布示例（假设当前版本为 0.9.1）：
#   make version prepatch preid=alpha   # 0.9.1 → 0.9.2-alpha.0
#   make version preminor preid=beta    # 0.9.1 → 0.10.0-beta.0
#   make version premajor preid=alpha   # 0.9.1 → 1.0.0-alpha.0
#
# 选项：
#   --preid <id>          预发布标识：不带给数字段（0.2.0-0），给了是 0.2.0-rc.0
#   -m, --message <msg>   提交信息，默认就是版本号本身（同 npm 的默认）
#   -v, --verbose         透传 cargo / pnpm 的原始输出（默认只留一行结论）
#   --no-git-tag-version  只改版本号并同步 lock，不提交、不打标签（同 npm）
#   -n, --dry-run         只打印将要写入的版本号，不动任何文件
#   -h, --help            显示本说明
#
# 前置检查（都不允许绕过）：
#   1) 工作区必须干净（版本提交只应包含版本号本身）
#   2) 目标标签不能已存在
#
# 测试与代码质量检查在发布前手工执行；本脚本只负责同步版本号、lock、提交和标签。
#
# 版本号落点（新增落点时改下面的变量）
#   后端  Cargo.toml 的 [workspace.package]（唯一来源）、Cargo.lock（cargo update --workspace）
#   接口  api-doc/openapi.json（本地生成物，被 gitignore）的 info 由 utoipa 自动取 server-api
#         的 Cargo 元数据（包名 / authors / 版本），版本号无需在源码里单独维护
#   前端  web/package.json、admin/package.json、api-doc/package.json；pnpm-lock.yaml（pnpm install --lockfile-only）
#   前端运行时展示的版本号由构建时从仓库根 Cargo.toml 注入（web/vite.config.ts），不需要单独维护
set -euo pipefail

cd "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/.."

cargo_manifest="Cargo.toml"
cargo_lock="Cargo.lock"
pnpm_lock="pnpm-lock.yaml"
openapi_json="api-doc/openapi.json"
frontend_packages=(web/package.json admin/package.json api-doc/package.json)

usage() {
    awk 'NR > 1 && /^#/ { sub(/^# ?/, ""); print; next } NR > 1 { exit }' "${BASH_SOURCE[0]}"
}

# 输出样式：终端上给颜色和符号，管道 / 日志里自动退化成纯文本
# CLICOLOR_FORCE=1 强制上色 > NO_COLOR 关闭 > 看 stdout 是不是终端
if [[ ${CLICOLOR_FORCE:-0} == 1 ]]; then
    use_color=1
elif [[ -n ${NO_COLOR:-} || ! -t 1 ]]; then
    use_color=0
else
    use_color=1
fi
if [[ $use_color -eq 1 ]]; then
    c_reset=$'\033[0m' c_bold=$'\033[1m' c_dim=$'\033[2m'
    c_red=$'\033[31m' c_green=$'\033[32m' c_yellow=$'\033[33m' c_cyan=$'\033[36m'
else
    c_reset= c_bold= c_dim= c_red= c_green= c_yellow= c_cyan=
fi

# 统一出口：管道被提前关闭（如 | head）时不要吐 write error
print_line() { printf '%s\n' "$1" 2>/dev/null || true; }
# 一行标题：<工具> · <动作>
title() { print_line "${c_bold}${c_cyan}$*${c_reset}"; }
# 缩进一层的次要信息（落点、原始输出等）
sub() { print_line "  ${c_dim}$*${c_reset}"; }
# 缩进两层的清单项
item() { print_line "    ${c_dim}$*${c_reset}"; }
# 透传的工具原始输出（-v 时用）
raw() { print_line "  ${c_dim}│ $*${c_reset}"; }
ok() { print_line "  ${c_green}✓${c_reset} $*"; }
note() { print_line "  ${c_dim}•${c_reset} $*"; }
warn() { printf '  %s!%s %s\n' "$c_yellow" "$c_reset" "$*" >&2 || true; }

# 错误：首行带 ✗，多行信息（如脏文件清单）缩进展示
die() {
    local first=1 line
    while IFS= read -r line; do
        if [[ $first -eq 1 ]]; then
            printf '%s✗ 错误：%s%s\n' "$c_red" "$line" "$c_reset" >&2
            first=0
        else
            printf '  %s%s%s\n' "$c_dim" "$line" "$c_reset" >&2
        fi
    done <<<"$*"
    exit 1
}

# 跑一条同步命令：成功只报一行结论，失败把原始输出原样贴出来（-v 时始终透传）
run_step() { # <标签> <对应 lock 文件> <命令...>
    local label=$1 lock=$2
    shift 2
    local out members
    if ! out=$("$@" 2>&1); then
        printf '%s\n' "$out" >&2
        die "$label 同步失败"
    fi
    if [[ $verbose -eq 1 && -n $out ]]; then
        while IFS= read -r line; do raw "$line"; done <<<"$out"
    fi
    members=$(printf '%s\n' "$out" | grep -c 'Updating ' || true)
    if git diff --quiet -- "$lock"; then
        ok "$label 无变化"
    elif [[ $members -gt 0 ]]; then
        ok "$label 已更新（$members 个 workspace 成员）"
    else
        ok "$label 已更新"
    fi
}

# 版本号在文件里必须是唯一一处，否则拒绝改（防止误改同名别的字段）
check_single() {
    local file=$1 pattern=$2 what=$3 count
    count=$(grep -cE "$pattern" "$file")
    [[ $count -eq 1 ]] || die "$what 不是唯一一处（$count 处），请手动确认后再跑"
}

# 读某个 Cargo.toml 里指定小节（workspace.package / package）的版本号，没有则输出空
read_manifest_version() {
    local file=$1 section=$2
    awk -v section="$section" '
        $0 == "[" section "]" { in_section = 1; next }
        /^\[/ { in_section = 0 }
        in_section && /^version[[:space:]]*=/ { gsub(/"/, "", $3); print $3; exit }
    ' "$file"
}

# 递增版本号：semver_inc <kind> <preid> <version>
semver_inc() {
    local kind=$1 preid=$2 version=$3
    version=${version%%+*} # 丢掉 build metadata（semver 的 inc 不保留它）

    local core=$version pre=""
    if [[ $core == *-* ]]; then
        pre=${core#*-}
        core=${core%%-*}
    fi
    local major minor patch
    IFS=. read -r major minor patch <<<"$core"

    local -a segments=()
    if [[ -n $pre ]]; then
        IFS=. read -ra segments <<<"$pre"
    fi

    case $kind in
        major)
            # 已经是 X.0.0-pre 时只摘预发布段，不再进一位（同 node-semver）
            if ((minor != 0 || patch != 0)) || [[ ${#segments[@]} -eq 0 ]]; then
                major=$((major + 1))
            fi
            minor=0
            patch=0
            segments=()
            ;;
        minor)
            if ((patch != 0)) || [[ ${#segments[@]} -eq 0 ]]; then
                minor=$((minor + 1))
            fi
            patch=0
            segments=()
            ;;
        patch)
            if [[ ${#segments[@]} -eq 0 ]]; then
                patch=$((patch + 1))
            fi
            segments=()
            ;;
        premajor)
            major=$((major + 1))
            minor=0
            patch=0
            segments=()
            ;;
        preminor)
            minor=$((minor + 1))
            patch=0
            segments=()
            ;;
        prepatch)
            patch=$((patch + 1))
            segments=()
            ;;
        prerelease)
            # 不是预发布版时等同 prepatch（同 node-semver）
            if [[ ${#segments[@]} -eq 0 ]]; then
                patch=$((patch + 1))
            fi
            ;;
        *) die "不支持的递增类型：$kind" ;;
    esac

    # pre* 系列：补预发布段；已有预发布段时递增最后一段数字，没有数字就补 .0
    if [[ $kind == pre* ]]; then
        if [[ ${#segments[@]} -eq 0 ]]; then
            segments=(0)
        else
            local i bumped=0
            for ((i = ${#segments[@]} - 1; i >= 0; i--)); do
                if [[ ${segments[i]} =~ ^[0-9]+$ ]]; then
                    segments[i]=$((segments[i] + 1))
                    bumped=1
                    break
                fi
            done
            if [[ $bumped -eq 0 ]]; then
                segments+=("0")
            fi
        fi
        if [[ -n $preid ]]; then
            if [[ ${segments[0]} != "$preid" || ! ${segments[1]:-} =~ ^[0-9]+$ ]]; then
                segments=("$preid" "0")
            fi
        fi
    fi

    local out="$major.$minor.$patch"
    if [[ ${#segments[@]} -gt 0 ]]; then
        local joined=${segments[0]} i
        for ((i = 1; i < ${#segments[@]}; i++)); do
            joined+=".${segments[i]}"
        done
        out+="-$joined"
    fi
    printf '%s\n' "$out"
}

kind=""
preid=""
message=""
git_tag=1
dry_run=0
verbose=0

while [[ $# -gt 0 ]]; do
    case $1 in
        major | minor | patch | premajor | preminor | prepatch | prerelease)
            [[ -z $kind ]] || die "重复指定递增类型：$1"
            kind=$1
            shift
            ;;
        --preid)
            [[ $# -ge 2 ]] || die "--preid 缺少取值"
            preid=$2
            shift 2
            ;;
        --preid=*)
            preid=${1#*=}
            shift
            ;;
        -m | --message)
            [[ $# -ge 2 ]] || die "$1 缺少取值"
            message=$2
            shift 2
            ;;
        --message=*)
            message=${1#*=}
            shift
            ;;
        --no-git-tag-version)
            git_tag=0
            shift
            ;;
        -n | --dry-run)
            dry_run=1
            shift
            ;;
        -v | --verbose)
            verbose=1
            shift
            ;;
        -h | --help)
            usage
            exit 0
            ;;
        *)
            printf '未知参数：%s\n\n' "$1" >&2
            usage >&2
            exit 1
            ;;
    esac
done

[[ -n $kind ]] || {
    usage >&2
    exit 1
}

title "rust-web-template · 版本递增（$kind${preid:+，preid=$preid}）"

# 1) 当前版本号：以后端 workspace 为准
current=$(read_manifest_version "$cargo_manifest" "workspace.package")
[[ -n $current ]] || die "读不到 $cargo_manifest 里 [workspace.package] 的 version"
[[ $current =~ ^[0-9]+\.[0-9]+\.[0-9]+(-[0-9A-Za-z.-]+)?(\+[0-9A-Za-z.-]+)?$ ]] ||
    die "当前版本号不是合法 semver：$current"

# 2) 成员 crate 必须继承 workspace 版本，否则这里改不到
while IFS= read -r manifest; do
    [[ $manifest == ./"$cargo_manifest" ]] && continue
    member_version=$(read_manifest_version "$manifest" "package")
    if [[ -n $member_version && $member_version != true ]]; then
        die "$manifest 写死了包版本号（${member_version}），请改成 version.workspace = true —— 全仓只保留一个版本号"
    fi
done < <(find . -name Cargo.toml -not -path './target/*' -not -path '*/node_modules/*' | sort)

next=$(semver_inc "$kind" "$preid" "$current")
[[ $next != "$current" ]] || die "版本号没有变化：$current"

targets=(
    "$cargo_manifest"
    "$cargo_lock"
    "${frontend_packages[@]}"
)
targets+=("$pnpm_lock")

for file in "${targets[@]}"; do
    [[ -f $file ]] || die "找不到 $file"
done

# 3) 打版本前工作区必须干净：版本提交里只应该有版本号本身，没有绕过开关
dirty=$(git status --porcelain)
[[ -z $dirty ]] || die "工作区有未提交改动，先提交或清理再打版本：
$dirty"
if [[ $git_tag -eq 1 ]] && git rev-parse -q --verify "refs/tags/v$next" >/dev/null; then
    die "标签 v$next 已存在：换个递增类型，或先删掉这个标签（git tag -d v${next}）"
fi

# 3.5) 落点自检：每个落点的版本号都必须是唯一一处，先查完再动手，避免改到一半
for file in "${frontend_packages[@]}"; do
    check_single "$file" '^[[:space:]]*"version": "' "$file 里的 \"version\""
done
if [[ -f $openapi_json ]]; then
    check_single "$openapi_json" '^[[:space:]]*"version": "' "$openapi_json 里的 info.version"
fi

printf '  %s%s%s %s→%s %s%s%s\n' "$c_dim" "$current" "$c_reset" "$c_dim" "$c_reset" "$c_bold$c_cyan" "$next" "$c_reset"
if [[ $git_tag -eq 1 ]]; then
    ok "前置检查：工作区干净、标签 v$next 未占用"
else
    ok "前置检查：工作区干净"
fi
ok "版本号落点：全部在预期位置"
note "将更新："
for file in "${targets[@]}"; do
    item "$file"
done

if [[ $dry_run -eq 1 ]]; then
    note "--dry-run：不改文件、不提交"
    note "下一步：去掉 --dry-run 真正执行"
    exit 0
fi

# 4) 写版本号
NEW_VERSION=$next perl -0pi -e 's/(\[workspace\.package\][\s\S]*?version\s*=\s*)"[^"]*"/$1"$ENV{NEW_VERSION}"/' "$cargo_manifest"
[[ $(read_manifest_version "$cargo_manifest" "workspace.package") == "$next" ]] ||
    die "写入 $cargo_manifest 失败"

for file in "${frontend_packages[@]}"; do
    NEW_VERSION=$next perl -pi -e 's/^(\s*"version":\s*)"[^"]*"/$1"$ENV{NEW_VERSION}"/' "$file"
    grep -qE "^[[:space:]]*\"version\": \"$next\"" "$file" || die "写入 $file 失败"
done

# api-doc/openapi.json 是 gitignore 的本地生成物：在就顺手改，不在就跳过
# （重跑 make generate-openapi 时 utoipa 会带上 server-api 的新版本）
if [[ -f $openapi_json ]]; then
    NEW_VERSION=$next perl -pi -e 's/^(\s*"version":\s*)"[^"]*"/$1"$ENV{NEW_VERSION}"/' "$openapi_json"
    grep -qE "^[[:space:]]*\"version\": \"$next\"" "$openapi_json" || die "写入 $openapi_json 失败"
else
    note "跳过还没生成的 ${openapi_json}（make generate-openapi 会带上新版本）"
fi
ok "已写入版本号"

# 5) 同步 lock：只改 workspace 成员自己的版本，不动依赖解析结果
run_step "$cargo_lock" "$cargo_lock" cargo update --workspace

if command -v pnpm >/dev/null 2>&1; then
    run_step "$pnpm_lock" "$pnpm_lock" pnpm install --lockfile-only
else
    warn "跳过 ${pnpm_lock}：没找到 pnpm 命令"
fi

# 6) 提交 + 打标签（同 npm version 的默认：提交信息就是版本号，标签 v<版本>）
changed=()
while IFS= read -r path; do
    [[ -n $path ]] && changed+=("$path")
done < <(git diff --name-only -- "${targets[@]}")

note "本次改动：${#changed[@]} 个文件"
for path in "${changed[@]}"; do
    item "$path"
done

if [[ $git_tag -eq 0 ]]; then
    note "--no-git-tag-version：改动留在工作区，未提交"
    exit 0
fi

git add -- "${changed[@]}"
git commit -q -m "${message:-$next}" -- "${changed[@]}"
git tag -a "v$next" -m ""
ok "已提交 $(git rev-parse --short HEAD)、已打标签 v$next"
note "下一步：git push --follow-tags"
