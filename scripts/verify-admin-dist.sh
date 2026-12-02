#!/usr/bin/env bash
#
# 校验管理后台构建产物，发布脚本自动调用，也可手工执行。
# 用法：bash scripts/verify-admin-dist.sh <test|production> [dist 目录]
set -euo pipefail

mode=${1:-}
dist=${2:-admin/dist}

fail() {
    printf '✗ 产物校验失败（%s）：%s\n' "$mode" "$*" >&2
    exit 1
}

case "$mode" in
    test | production) ;;
    *) fail "模式必须是 test 或 production" ;;
esac

[ -f "$dist/index.html" ] || fail "找不到 ${dist}/index.html，构建不完整"

grep_dist() { grep -rIl -- "$1" "$dist" 2>/dev/null | head -n1 || true; }
has_text() { grep -rIq -- "$1" "$dist" 2>/dev/null; }

must_have() {
    has_text "$1" || fail "缺少 $2（规则：必须包含 $1）"
}

must_not_have() {
    local file
    file=$(grep_dist "$1")
    [ -z "$file" ] || fail "命中 $2（规则：不得包含 $1，文件：${file#"$dist"/}）"
}

if [ "$mode" = "test" ]; then
    must_have 'https://api-test.example.com' '测试 API 基址'
    must_have 'https://www-test.example.com' '测试主域'

    must_not_have 'https://api.example.com' '生产 API 基址'
    must_not_have 'https://www.example.com' '生产主域'
    must_not_have 'localhost:9528' '开发后端地址'
    must_not_have 'localhost:5193' '本地后台地址'
    must_not_have 'www-test.example.com/home' '前台站公开页入口'
else
    must_have 'https://api.example.com' '生产 API 基址'
    must_have 'https://www.example.com' '生产主域'

    must_not_have 'https://api-test.example.com' '测试 API 基址'
    must_not_have 'https://www-test.example.com' '测试主域'
    must_not_have 'localhost:9528' '开发后端地址'
    must_not_have 'localhost:5193' '本地后台地址'
    must_not_have 'www.example.com/home' '前台站公开页入口'
fi

printf '✓ 后台产物校验通过（%s）：%s\n' "$mode" "$dist"
