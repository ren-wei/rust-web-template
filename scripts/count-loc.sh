#!/usr/bin/env bash
#
# 一次性统计脚本：按语言分组统计本仓库代码行数。
#
# 用法：bash scripts/count-loc.sh
#
# 口径：
#   total   全部行
#   code    非空、且不在注释里的行（行尾注释算代码行）
#   comment 注释行（`//`、`#`、`--`、`/* */`、`<!-- -->` 块内的行都算）
#   blank   空行
#
# 排除构建产物与依赖（target、node_modules、dist、.pnpm-store）与锁文件；
# 生成代码（server/model/src/entities、api-doc/src）单独成组，不混进手写代码。
#
# 兼容 macOS 自带的 bash 3.2：没有 mapfile（更没有 mapfile -d），只能用 read -d '' 循环；
# 空数组配合 set -u 会让 "${A[@]}" 直接报 unbound variable，所以数组展开统一写成
# "${A[@]+"${A[@]}"}"，0 文件的分组交给 count 的零参数分支处理。

set -euo pipefail

cd "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/.."

# 收集文件：files <find 条件...>
files() {
    find . \
        \( -name .git -o -name target -o -name node_modules -o -name dist -o -name .pnpm-store \) -prune -o \
        \( -name pnpm-lock.yaml -o -name Cargo.lock -o -name openapi.json \) -prune -o \
        \( "$@" \) -print0
}

ALL_RS=();   while IFS= read -r -d '' f; do ALL_RS+=("$f");   done < <(files -name '*.rs')
ALL_VUE=();  while IFS= read -r -d '' f; do ALL_VUE+=("$f");  done < <(files -name '*.vue')
ALL_TS=();   while IFS= read -r -d '' f; do ALL_TS+=("$f");   done < <(files -name '*.ts' -o -name '*.tsx')
ALL_SQL=();  while IFS= read -r -d '' f; do ALL_SQL+=("$f");  done < <(files -name '*.sql')
ALL_MD=();   while IFS= read -r -d '' f; do ALL_MD+=("$f");   done < <(files -name '*.md')
ALL_CONF=(); while IFS= read -r -d '' f; do ALL_CONF+=("$f"); done < <(files -name '*.yaml' -o -name '*.yml' \
    -o -name '*.toml' -o -name '*.sh' -o -name 'Makefile' -o -name 'Dockerfile' -o -name '*.json')

# 拆分生成代码
split_gen() { # split_gen <前缀> <数组名...>
    local prefix=$1; shift
    for path in "$@"; do
        case "$path" in
            "$prefix"*) GEN+=("$path") ;;
            *) SRC+=("$path") ;;
        esac
    done
}

SRC=(); GEN=()
split_gen "./server/model/src/entities/" "${ALL_RS[@]+"${ALL_RS[@]}"}"
RS_GEN=("${GEN[@]+"${GEN[@]}"}"); RS_SRC=("${SRC[@]+"${SRC[@]}"}")
SRC=(); GEN=()
split_gen "./api-doc/src/" "${ALL_TS[@]+"${ALL_TS[@]}"}"
TS_GEN=("${GEN[@]+"${GEN[@]}"}"); TS_SRC=("${SRC[@]+"${SRC[@]}"}")

# 统计一组文件：count <注释风格> <文件...>
count() {
    local kind=$1; shift
    if [ $# -eq 0 ]; then
        echo "0 0 0 0"
        return
    fi
    awk -v kind="$kind" '
        {
            total++
            line = $0
            sub(/^[ \t]+/, "", line)
            if (line == "") { blank++; next }
            if (block) { comment++; if (line ~ /\*\// || line ~ /-->/) block = 0; next }
            if (kind == "hash") {
                if (line ~ /^#/) { comment++; next }
            } else if (kind == "sql") {
                if (line ~ /^--/) { comment++; next }
            } else if (kind == "markup") {
                if (line ~ /^<!--/) { comment++; if (line !~ /-->/) block = 1; next }
            } else {
                if (line ~ /^\/\//) { comment++; next }
                if (line ~ /^\/\*/) { comment++; if (line !~ /\*\//) block = 1; next }
                if (line ~ /^<!--/) { comment++; if (line !~ /-->/) block = 1; next }
            }
            code++
        }
        END { printf "%d %d %d %d\n", total, code, comment, blank }
    ' "$@"
}

GRAND=0
report() { # report <标签> <注释风格> <文件...>
    local label=$1 kind=$2; shift 2
    local total code comment blank
    read -r total code comment blank < <(count "$kind" "$@")
    GRAND=$((GRAND + total))
    printf '%-12s 文件 %4d   总行 %7d   代码 %7d   注释 %6d   空行 %6d\n' \
        "$label" "$#" "$total" "$code" "$comment" "$blank"
}

echo "== 代码行数（按语言） =="
report "Rust"        slash "${RS_SRC[@]+"${RS_SRC[@]}"}"
report "Vue"         slash "${ALL_VUE[@]+"${ALL_VUE[@]}"}"
report "TypeScript"  slash "${TS_SRC[@]+"${TS_SRC[@]}"}"
report "SQL"         sql   "${ALL_SQL[@]+"${ALL_SQL[@]}"}"
report "Markdown"    markup "${ALL_MD[@]+"${ALL_MD[@]}"}"
report "配置/脚本"   hash  "${ALL_CONF[@]+"${ALL_CONF[@]}"}"
echo "---"
report "Rust 实体"   slash "${RS_GEN[@]+"${RS_GEN[@]}"}"
report "api-doc"     slash "${TS_GEN[@]+"${TS_GEN[@]}"}"
printf '%-12s 合计总行 %d\n' "" "$GRAND"

echo
echo "== 单文件 Top 10（按总行数） =="
printf '%s\0' "${RS_SRC[@]+"${RS_SRC[@]}"}" "${ALL_VUE[@]+"${ALL_VUE[@]}"}" \
    "${TS_SRC[@]+"${TS_SRC[@]}"}" "${ALL_SQL[@]+"${ALL_SQL[@]}"}" "${ALL_MD[@]+"${ALL_MD[@]}"}" \
    | xargs -0 wc -l 2>/dev/null | sort -rn | sed -n '2,11p' | awk '{printf "%6d  %s\n", $1, $2}'
