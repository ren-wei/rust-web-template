#!/usr/bin/env bash
#
# 本机执行：一键发布（后端 + 前台站 + 后台），一个环境一条命令
# 用法：bash deploy.sh test|prod
#
# 四个步骤按顺序执行，任一步失败立即中止（不会带着半套产物继续往下发）：
#   1. scripts/release-pack.sh        构建 release 二进制并打成发布包（打包一次，两个环境共用这个包）
#   2. scripts/deploy-backend.sh      上传发布包 → 服务器落位（迁移 → roles.sql → 兼容性校验 → 重启）
#   3. scripts/deploy-web.sh          构建前台站产物 → 发布到 nginx 站点
#   4. scripts/deploy-admin.sh        构建后台产物 → 发布到 nginx 站点
# test 把后三步换成对应的 -test 版本（打包脚本两环境共用，没有 -test）。
#
# 服务器地址取自环境变量，脚本不内置默认值：
#   prod → SITE_HOST；test → TEST_SITE_HOST（形如 admin@1.2.3.4，export 进 ~/.zshrc 只需一次）
# 前置：当前提交正好在某个 tag 上、且工作区干净（发版前先 `make version patch`）。
#
# 只想跑其中一步、或要给单个脚本透传开关（--skip-migrate / --skip-roles / --skip-build 等）时，
# 直接调那个脚本，不要用本脚本。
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
    c_reset=$'\033[0m' c_dim=$'\033[2m' c_bold=$'\033[1m' c_cyan=$'\033[36m' c_green=$'\033[32m' c_red=$'\033[31m'
else
    c_reset= c_dim= c_bold= c_cyan= c_green= c_red=
fi
print_line() { printf '%s\n' "$1" 2>/dev/null || true; }
step() { print_line "  ${c_dim}•${c_reset} $*"; }
note() { print_line "  ${c_dim}→ $*${c_reset}"; }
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

cd "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"

pack_script=scripts/release-pack.sh
case "${1:-}" in
    test)
        env_label=测试环境
        host_var=TEST_SITE_HOST
        backend_script=scripts/deploy-backend-test.sh
        web_script=scripts/deploy-web-test.sh
        admin_script=scripts/deploy-admin-test.sh
        ;;
    prod)
        env_label=生产环境
        host_var=SITE_HOST
        backend_script=scripts/deploy-backend.sh
        web_script=scripts/deploy-web.sh
        admin_script=scripts/deploy-admin.sh
        ;;
    *)
        fail "用法：bash deploy.sh test|prod（收到：'${1:-<空>}'）"
        ;;
esac
if [ "$#" -gt 1 ]; then
    fail "只接受一个参数：bash deploy.sh test|prod"
fi

for script in "$pack_script" "$backend_script" "$web_script" "$admin_script"; do
    [ -f "$script" ] || fail "找不到脚本 ${script}：请在仓库里、脚本齐全的情况下执行"
done
if [ -z "${!host_var:-}" ]; then
    fail "环境变量 $host_var 未设置：先 export $host_var=admin@1.2.3.4（写进 ~/.zshrc 只需一次）"
fi

printf '\n%s发布目标：%s%s\n' "$c_bold" "$env_label" "$c_reset"
step "打包 → 后端 → 前台站 → 后台，共 4 步，任一步失败即中止"
step "服务器地址取 \$$host_var"

run_step() {
    local index=$1 name=$2 desc=$3 script=$4
    printf '\n%s[%s/4] %s：%s%s\n' "$c_cyan$c_bold" "$index" "$name" "$desc" "$c_reset"
    note "bash $script"
    bash "$script" || fail "第 ${index} 步（${name}）失败：已中止，后续步骤未执行"
}

run_step 1 打包 "构建 release 二进制并生成发布包（两个环境共用）" "$pack_script"
run_step 2 后端 "上传发布包，服务器侧落位（迁移 → roles.sql → 兼容性校验 → 重启）" "$backend_script"
run_step 3 前台站 "构建并发布主域静态站点" "$web_script"
run_step 4 后台 "构建并发布后台静态站点" "$admin_script"

printf '\n%s✓ %s发布完成（后端 + 前台站 + 后台）%s\n\n' "$c_green" "$env_label" "$c_reset"
