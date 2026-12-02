#!/usr/bin/env bash
#
# 本机执行：构建前台站生产环境产物并发布到生产站点
#   1) pnpm --filter web build（走 .env.production）
#   2) 打包上传到服务器临时目录（默认 /tmp/rust-web-template-web）
#   3) 在服务器上增量覆盖 nginx root，最后原子替换 index.html（失败时恢复旧 index）
#
# 用法：bash scripts/deploy-web.sh [--skip-build] [--host <user@host>] [--root <web root>]
# 环境变量：SITE_HOST（服务器地址，必填，形如 admin@1.2.3.4；也可用 --host 传）
#           SITE_ROOT / SITE_STAGING（都有默认值，一般不用传）
#           SITE_URL（部署后检查的站点地址，默认由 SITE_ROOT 目录名推导）
#           EXPECTED_COMMIT（绑定的目标提交，完整 SHA）、DEPLOY_HOST / DEPLOY_USER
#           DEPLOY_SSH_KEY / DEPLOY_KNOWN_HOSTS / DEPLOY_SSH_BATCH_MODE
#
# 这是生产脚本：目标目录按生产域名给默认值，且拒绝以测试站点为发布目标。
# 测试环境用 scripts/deploy-web-test.sh（走 build:test，站点地址指向测试域名）。
set -euo pipefail

# 输出样式：终端上色，管道 / 日志里退化成纯文本（CLICOLOR_FORCE=1 强制上色，NO_COLOR 关闭）
if [ "${CLICOLOR_FORCE:-0}" = "1" ]; then
    use_color=1
elif [ -n "${NO_COLOR:-}" ] || [ ! -t 1 ]; then
    use_color=0
else
    use_color=1
fi
if [ "$use_color" = "1" ]; then
    c_reset=$'\033[0m' c_dim=$'\033[2m' c_green=$'\033[32m' c_yellow=$'\033[33m' c_red=$'\033[31m'
else
    c_reset= c_dim= c_green= c_yellow= c_red=
fi
print_line() { printf '%s\n' "$1" 2>/dev/null || true; }
step() { print_line "  ${c_dim}•${c_reset} $*"; }
ok() { print_line "  ${c_green}✓${c_reset} $*"; }
warn() { printf '  %s!%s %s\n' "$c_yellow" "$c_reset" "$*" >&2 || true; }
hint() { printf '  %s%s%s\n' "$c_dim" "$*" "$c_reset" >&2 || true; }
fail() {
    local first=1 line
    while IFS= read -r line; do
        if [ "$first" = "1" ]; then
            printf '%s✗ 错误：%s%s\n' "$c_red" "$line" "$c_reset" >&2
            first=0
        else
            printf '  %s%s%s\n' "$c_dim" "$line" "$c_reset" >&2
        fi
    done <<<"$*"
    exit 1
}

script_dir=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
# shellcheck source=scripts/lib/release-guard.sh
source "$script_dir/lib/release-guard.sh"

host=${SITE_HOST:-${DEPLOY_HOST:-}}
web_root=${SITE_ROOT:-/var/www/www.example.com}
staging=${SITE_STAGING:-/tmp/rust-web-template-web}
site_url=${SITE_URL:-}
skip_build=0

while [ $# -gt 0 ]; do
    case $1 in
        --skip-build) skip_build=1 ;;
        --host) host=$2; shift ;;
        --root) web_root=$2; shift ;;
        -h|--help) sed -n '2,13p' "$0"; exit 0 ;;
        *) fail "未知参数 $1" ;;
    esac
    shift
done

# 服务器地址不写死在脚本里：--host 或 SITE_HOST 都没有就提醒
if [ -z "$host" ]; then
    printf '%s✗ 错误：没有指定服务器地址。%s\n' "$c_red" "$c_reset" >&2
    hint "用法：SITE_HOST=<user@host> bash scripts/deploy-web.sh"
    hint "或：  bash scripts/deploy-web.sh --host <user@host>"
    exit 1
fi
host=$(release_normalize_host "$host")

release_ssh_options

# 生产脚本不往测试站点发：生产产物里的 API 域名指向生产域，发到测试站会让测试页面打生产接口
case "$web_root" in
    *www-test.example.com*)
        fail "目标目录 $web_root 是测试站点，生产脚本拒绝发布。
测试环境请用：SITE_HOST=<test host> bash scripts/deploy-web-test.sh" ;;
esac

cd "$script_dir/.."

release_guard production || exit 1
ok "发布 ${RELEASE_LABEL}（${RELEASE_SHORT}）"

if [ "$skip_build" -eq 0 ]; then
    # 必须是 production 模式：build:test 产物里的 API 域名指向 https://www-test.example.com
    pnpm --filter web build
fi

bash scripts/verify-web-dist.sh production web/dist || exit 1

step "上传 web/dist → $host:$staging"
tar -czf - -C web/dist . \
    | ssh "${RELEASE_SSH_OPTS[@]+"${RELEASE_SSH_OPTS[@]}"}" "$host" \
        "rm -rf '$staging' && mkdir -p '$staging' && tar -xzf - -C '$staging'"

ssh "${RELEASE_SSH_OPTS[@]+"${RELEASE_SSH_OPTS[@]}"}" "$host" \
    bash -s -- "$staging" "$web_root" "$site_url" <<'REMOTE'
set -euo pipefail
staging=$1
web_root=$2
site_url=${3:-}

if [ -z "$site_url" ]; then
    site_host=$(basename "$web_root")
    case "$site_host" in
        *.*) site_url="https://${site_host}" ;;
    esac
fi

[ -f "$staging/index.html" ] || { echo "错误：$staging 里没有 index.html，上传不完整" >&2; exit 1; }

# nginx 根目录漂移检查（路径以站点配置为准，示例见 docs/src/operations/domains.md）
if command -v nginx >/dev/null 2>&1; then
    sudo nginx -T 2>/dev/null | grep -q "$web_root" \
        || echo "警告：nginx 配置里没有引用 ${web_root}，确认生产站点根目录是否正确" >&2
fi

check_site() {
    [ -n "$site_url" ] || { echo "警告：未推导出站点地址，跳过 HTTP 检查" >&2; return 0; }
    command -v curl >/dev/null 2>&1 || { echo "错误：服务器没有 curl，无法验证 ${site_url}" >&2; return 1; }
    curl -fsS --max-time 10 "${site_url}/" >/dev/null || return 1
    # 再探一个深层路由：try_files 缺失时首页仍 200、深链会 404
    curl -fsS --max-time 10 "${site_url}/auth/login" >/dev/null || return 1
}

# 稳定目录增量发布：先覆盖 assets 与其他文件（不删除旧 assets），最后原子替换 index.html
index_backup="${web_root}.index.previous"
index_tmp="${web_root}.index.next"
new_index_active=0
restore_previous_index() {
    status=$?
    trap - EXIT
    if [ "$status" -ne 0 ] && [ "$new_index_active" -eq 1 ]; then
        echo "错误：站点检查失败，恢复旧 index.html" >&2
        if [ -f "$index_backup" ]; then
            sudo mv -f "$index_backup" "$web_root/index.html"
        else
            sudo rm -f "$web_root/index.html"
        fi
    fi
    sudo rm -f "$index_backup" "$index_tmp"
    exit "$status"
}
trap restore_previous_index EXIT

sudo mkdir -p "$web_root/assets"
sudo rm -f "$index_backup" "$index_tmp"
if [ -f "$web_root/index.html" ]; then
    sudo cp -a "$web_root/index.html" "$index_backup"
fi

# 不删除旧 assets：已打开的旧 index.html 仍能加载未访问过的旧 chunk
tar -C "$staging" --exclude=./index.html -cf - . \
    | sudo tar -C "$web_root" -xf -
sudo chown -R root:root "$web_root"
sudo find "$web_root" -type d -exec chmod 755 {} +
sudo find "$web_root" -type f -exec chmod 644 {} +

# 新 index.html 只引用已经就位的新 assets；同文件系统内 mv 为原子替换
sudo cp "$staging/index.html" "$index_tmp"
sudo chown root:root "$index_tmp"
sudo chmod 644 "$index_tmp"
sudo mv -f "$index_tmp" "$web_root/index.html"
new_index_active=1

check_site || { echo "错误：${site_url} 首页或 /auth/login 检查失败" >&2; exit 1; }
new_index_active=0
sudo rm -rf "$staging"
echo "已发布到 $web_root"
REMOTE

ok "完成：https://www.example.com"
