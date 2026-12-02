#!/usr/bin/env bash
#
# 本机执行：上传发布包 → 在服务器上跑落位脚本（scripts/deploy-release.sh）
# 对应 docs/src/operations/deploy.md「首次部署」第 2 步与「日常发布」的上传部分：
# 环境由脚本名决定（scripts/deploy-backend-test.sh 是指向本文件的软链）：
#   deploy-backend.sh        生产：地址取 SITE_HOST，落位脚本在远端叫 deploy-release.sh
#   deploy-backend-test.sh   测试：地址取 TEST_SITE_HOST，落位脚本在远端叫 deploy-release-test.sh
# 远端脚本按自己的文件名选包里的 production/ 或 test/，所以这条链路上没有环境开关参数。
# 打包是第 1 步（scripts/release-pack.sh），测试环境与生产环境共用同一个发布包，不在这里做。
#
# 用法：bash scripts/deploy-backend.sh [选项] [-- <落位脚本选项>]
#   --file <路径>      指定发布包，默认 ./rust-web-template-release.tgz
#   --no-run           只上传，不在服务器上执行落位（首次部署第 5、6 步要自己控制时机）
#   --host <user@host> 等价于 SITE_HOST / TEST_SITE_HOST（临时换机器用）
#   --staging <目录>   远端临时目录，默认 /tmp
#   --                 之后的参数原样透传给远端 deploy-release.sh
#                      例：-- --skip-migrate --skip-roles --no-restart
#
# 环境变量：
#   SITE_HOST          生产服务器地址，必填，形如 admin@1.2.3.4
#   TEST_SITE_HOST     测试服务器地址，必填（跑 deploy-backend-test.sh 时用它）
#   TEST_SITE_STAGING  远端临时目录，默认 /tmp
#   EXPECTED_COMMIT    要绑定的目标提交；设置后必须等于 HEAD
#   ALLOW_UNTAGGED     测试环境免 tag 发布时设为 1，允许非 tag 提交发布到测试环境
#   DEPLOY_HOST        SITE_HOST / TEST_SITE_HOST 未设置时的兜底地址
#   DEPLOY_USER        地址没有 user@ 时补上的登录用户
#   DEPLOY_SSH_KEY / DEPLOY_KNOWN_HOSTS / DEPLOY_SSH_BATCH_MODE  SSH 认证与主机校验
#   APP_DIR / ENV_FILE / SYSTEMD_DIR / APP_PORT / PG_CONTAINER / PG_DATABASE / PG_USER
#                      落位脚本的路径与环境覆盖，逐项透传给远端 sudo env
#
# 地址不写进脚本、也不内置默认值：先在 shell 里 `export SITE_HOST=admin@1.2.3.4`
# （写进 ~/.zshrc 等，只需一次），之后直接跑脚本，命令行不用再带前缀。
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

cd "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/.."

# 环境由脚本名决定：deploy-backend-test.sh（软链）→ 测试，其余 → 生产
case "$(basename "${BASH_SOURCE[0]}")" in
    *-test*)
        host_var=TEST_SITE_HOST
        release_script=deploy-release-test.sh
        release_env=test
        ;;
    *)
        host_var=SITE_HOST
        release_script=deploy-release.sh
        release_env=production
        ;;
esac

# shellcheck source=scripts/lib/release-guard.sh
source scripts/lib/release-guard.sh
release_guard "$release_env" || exit 1
ok "发布 ${RELEASE_LABEL}（${RELEASE_SHORT}）"

host=
staging=${TEST_SITE_STAGING:-/tmp}
file=rust-web-template-release.tgz
no_run=0
remote_args=()

while [ $# -gt 0 ]; do
    case $1 in
        --no-run) no_run=1 ;;
        --file) file=$2; shift ;;
        --host) host=$2; shift ;;
        --staging) staging=$2; shift ;;
        --) shift; remote_args+=("$@"); break ;;
        -h|--help) awk 'NR>1 && /^set -euo pipefail$/{exit} NR>1{print}' "$0"; exit 0 ;;
        *) fail "未知参数 $1（要传给落位脚本的参数请放在 -- 之后）" ;;
    esac
    shift
done

# 优先级：--host > ${host_var}（生产 SITE_HOST / 测试 TEST_SITE_HOST）> DEPLOY_HOST
host=${host:-${!host_var:-${DEPLOY_HOST:-}}}
if [ -z "$host" ]; then
    printf '%s✗ 错误：没有指定服务器地址。%s\n' "$c_red" "$c_reset" >&2
    hint "用法：export $host_var=<user@host>   # 一次导出，之后直接跑本脚本"
    hint "或：  bash scripts/$(basename "${BASH_SOURCE[0]}") --host <user@host>"
    exit 1
fi
host=$(release_normalize_host "$host")

release_ssh_options

[ -f "$file" ] || {
    fail "找不到发布包 ${file}，先执行 bash scripts/release-pack.sh（测试与生产共用这一个包）"
}

name=$(basename "$file")
step "上传 $file 与 $release_script → $host:$staging/"
scp "${RELEASE_SSH_OPTS[@]+"${RELEASE_SSH_OPTS[@]}"}" "$file" "$host:$staging/"
scp "${RELEASE_SSH_OPTS[@]+"${RELEASE_SSH_OPTS[@]}"}" scripts/deploy-release.sh "$host:$staging/$release_script"

if [ "$no_run" -eq 0 ]; then
    # 远端命令：路径与参数逐个 %q 转义，避免空格、引号在 ssh 两端被二次解释
    remote_env=()
    append_remote_env() {
        local key=$1 value=$2
        if [ -n "$value" ]; then
            remote_env+=("${key}=${value}")
        fi
    }
    append_remote_env APP_DIR "${APP_DIR:-${BACKEND_APP_DIR:-}}"
    append_remote_env ENV_FILE "${ENV_FILE:-${BACKEND_ENV_FILE:-}}"
    append_remote_env SYSTEMD_DIR "${SYSTEMD_DIR:-${BACKEND_SYSTEMD_DIR:-}}"
    append_remote_env APP_PORT "${APP_PORT:-${BACKEND_APP_PORT:-}}"
    append_remote_env PG_CONTAINER "${PG_CONTAINER:-${BACKEND_PG_CONTAINER:-}}"
    append_remote_env PG_DATABASE "${PG_DATABASE:-${BACKEND_PG_DATABASE:-}}"
    append_remote_env PG_USER "${PG_USER:-${BACKEND_PG_USER:-}}"
    append_remote_env DEPLOY_COMMIT "${DEPLOY_COMMIT:-${RELEASE_COMMIT:-}}"
    append_remote_env DEPLOY_VERSION "${DEPLOY_VERSION:-${RELEASE_LABEL:-}}"

    remote="sudo"
    if [ ${#remote_env[@]} -gt 0 ]; then
        remote="$remote env"
        for item in "${remote_env[@]}"; do
            remote="$remote $(printf '%q' "$item")"
        done
    fi
    remote="$remote bash $(printf '%q' "$staging/$release_script")"
    for arg in ${remote_args[@]+"${remote_args[@]}"}; do
        remote="$remote $(printf '%q' "$arg")"
    done
    remote="$remote $(printf '%q' "$staging/$name")"

    # 远端 sudo 需要 tty 输密码；stdin 不是终端时（管道、日志重定向）不加 -t，由 NOPASSWD 兜底
    ssh_cmd=(ssh "${RELEASE_SSH_OPTS[@]+"${RELEASE_SSH_OPTS[@]}"}")
    if [ -t 0 ]; then
        ssh_cmd+=(-t)
    fi
    step "在 $host 执行：$remote"
    "${ssh_cmd[@]}" "$host" "$remote"
fi
