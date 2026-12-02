#!/usr/bin/env bash
#
# 本机执行：构建 release 二进制并打成交付包
# 对应 docs/src/operations/deploy.md「首次部署」第 1 步。
#
# 用法：bash scripts/release-pack.sh [输出文件]
#   默认输出 ./rust-web-template-release.tgz
#
# 前置检查：生产发布要求当前提交正好在 tag 上且 tag 等于 workspace 版本；
# 测试环境可用 ALLOW_UNTAGGED=1 + EXPECTED_COMMIT 从非 tag 提交打包，但仍绑定提交 SHA。
#
# 包内布局与线上 /opt/rust-web-template 一致：
#   rust-web-template-server（服务端）
#   rust-web-template-migrate（数据库迁移，服务器上重启前执行）
#   server/resources/{application.yaml,ip2region.xdb,rbac_model.conf,email_templates/,...}
#   production/{rust-web-template.service,rust-web-template.socket,rust-web-template-deps.service,compose.yaml}
#   test/{rust-web-template-test.service,rust-web-template-test.socket,rust-web-template-test-deps.service,compose.yaml}
#   roles.sql（roles/RLS 同步，部署时以 root 执行）
#
# 一个包同时装两个环境：落位脚本按自己的文件名选目录（deploy-backend.sh 按目标环境上传时改名成
# deploy-release.sh / deploy-release-test.sh），
# 测试环境的单元名/应用目录/环境文件/端口都带 -test，两套可以装在同一台机器上。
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

# 发布件要对得上版本：默认要求当前提交在 tag 上，且工作区干净。
# 测试环境允许免 tag，但必须由 EXPECTED_COMMIT 锁定提交。
# shellcheck source=scripts/lib/release-guard.sh
source scripts/lib/release-guard.sh
release_env=${RELEASE_ENV:-production}
if [ -z "${RELEASE_ENV:-}" ] && [ "${ALLOW_UNTAGGED:-0}" = "1" ]; then
    release_env=test
fi
release_guard "$release_env" || exit 1

ok "打包 ${RELEASE_LABEL}（${RELEASE_SHORT}）"

output=${1:-rust-web-template-release.tgz}
staging=$(mktemp -d)
trap 'rm -rf "$staging"' EXIT

# 1) 构建二进制：目标必须是服务器上的 Linux，不能拿本机（macOS）产物——那是 Mach-O，
#    服务器执行时只会报 "Exec format error"。
#    默认交叉编译到 x86_64 musl（全静态，不依赖目标机的 glibc / libssl）；服务器是 arm64
#    就用 TARGET=aarch64-unknown-linux-musl。两者都要求本机装好 musl 交叉工具链。
target=${TARGET:-x86_64-unknown-linux-musl}
cargo_cmd=${CARGO:-cargo}
case "$target" in
x86_64-unknown-linux-musl)
    cross_cc=x86_64-linux-musl-gcc
    cross_cc_alt=x86_64-unknown-linux-musl-gcc
    elf_machine=3e00 # EM_X86_64
    ;;
aarch64-unknown-linux-musl)
    cross_cc=aarch64-linux-musl-gcc
    cross_cc_alt=aarch64-unknown-linux-musl-gcc
    elf_machine=b700 # EM_AARCH64
    ;;
*)
    fail "不支持的 TARGET=${target}（发布包只支持 x86_64 / aarch64 的 musl 目标）"
    ;;
esac

step "构建目标：$target"
if [ "$cargo_cmd" = "cross" ]; then
    command -v cross >/dev/null 2>&1 || fail "CARGO=cross，但找不到 cross 命令"
    step "使用 cross 容器工具链构建（非本机原生目标）"
else
    # macOS 上的 musl 交叉工具链有两种常见命名：Debian 风格 x86_64-linux-musl-gcc
    # （Jus/musl-cross 等 tap）与 messense/macos-cross-toolchains 的
    # x86_64-unknown-linux-musl-gcc，两个名字都认。
    if ! command -v "$cross_cc" >/dev/null 2>&1 && command -v "$cross_cc_alt" >/dev/null 2>&1; then
        cross_cc=$cross_cc_alt
    fi
    command -v "$cross_cc" >/dev/null 2>&1 || fail "找不到交叉编译器 ${cross_cc}（也接受 ${cross_cc_alt}）。
macOS 上先装：brew tap messense/macos-cross-toolchains && brew install ${target}
Debian/Ubuntu 上：apt install musl-tools"
    if ! rustup target list --installed 2>/dev/null | grep -qx "$target"; then
        step "安装标准库：rustup target add $target"
        rustup target add "$target" || fail "rustup target add $target 失败"
    fi

    # C 依赖（ring、vendored OpenSSL）要用同一套交叉工具链编译。
    # ar / ranlib 允许回退到宿主的同名工具：它们只是把已经编好的目标文件打包成静态库，
    # 本身与目标架构无关。macOS 的 musl-cross 三件套齐全，Debian/Ubuntu 的 musl-tools
    # 只有 *-gcc 包装器（`musl-gcc -print-prog-name=ar` 自己就指向宿主的 ar），
    # 写死 ${cross_cc%-gcc}-ar 会在后者上直接报 "failed to find tool ...-musl-ar"。
    tri=${target//-/_}
    ar=${cross_cc%-gcc}-ar
    ranlib=${cross_cc%-gcc}-ranlib
    if ! command -v "$ar" >/dev/null 2>&1; then
        ar=$("$cross_cc" -print-prog-name=ar 2>/dev/null || true)
        command -v "$ar" >/dev/null 2>&1 || ar=ar
    fi
    if ! command -v "$ranlib" >/dev/null 2>&1; then
        ranlib=$("$cross_cc" -print-prog-name=ranlib 2>/dev/null || true)
        command -v "$ranlib" >/dev/null 2>&1 || ranlib=ranlib
    fi
    command -v "$ar" >/dev/null 2>&1 || fail "找不到可用的 ar（${cross_cc%-gcc}-ar 与宿主 ar 都不可用）"
    command -v "$ranlib" >/dev/null 2>&1 || fail "找不到可用的 ranlib（${cross_cc%-gcc}-ranlib 与宿主 ranlib 都不可用）"
    step "交叉工具链：CC=$cross_cc AR=$ar RANLIB=$ranlib"
    printf -v "CC_$tri" '%s' "$cross_cc"
    printf -v "AR_$tri" '%s' "$ar"
    printf -v "RANLIB_$tri" '%s' "$ranlib"
    export "CC_$tri" "AR_$tri" "RANLIB_$tri"
    # rustc 链接最终二进制不读 CC_* 变量，默认直接调用宿主 cc：Linux 上 cc 就是 gcc
    # 没问题，macOS 上 cc 是 clang（不认 --as-needed / -Bstatic 这些 GNU ld 参数），
    # 链接阶段必炸。这里把交叉 gcc 显式指定为该目标的链接器。
    tri_upper=$(printf '%s' "$tri" | tr '[:lower:]' '[:upper:]')
    printf -v "CARGO_TARGET_${tri_upper}_LINKER" '%s' "$cross_cc"
    export "CARGO_TARGET_${tri_upper}_LINKER"
fi

"$cargo_cmd" build --bin rust-web-template-server --release --no-default-features --target "$target"
"$cargo_cmd" build --bin migration --release --target "$target"

# 产物必须是目标平台的 ELF：本机产物是 Mach-O，混进包里要到服务器上才炸
target_root=${CARGO_TARGET_DIR:-target}
binaries_dir="$target_root/$target/release"
for bin in rust-web-template-server migration; do
    file="$binaries_dir/$bin"
    [ -f "$file" ] || fail "构建产物不存在：$file"
    magic=$(od -An -tx1 -N4 "$file" | tr -d ' \n')
    machine=$(od -An -tx1 -j18 -N2 "$file" | tr -d ' \n')
    [ "$magic" = "7f454c46" ] && [ "$machine" = "$elf_machine" ] ||
        fail "$bin 不是 $target 的 ELF（magic=${magic} e_machine=${machine}），拒绝打包"
done

# 2) 按线上布局组装（resources 的目录名不能改，应用按相对路径读取）
mkdir -p "$staging/server"
install -m 755 "$binaries_dir/rust-web-template-server" "$staging/"
install -m 755 "$binaries_dir/migration" "$staging/rust-web-template-migrate"
cp -a server/resources "$staging/server/"

# 3) 两套环境的部署件：各自带单元与 compose
#    - 生产的 compose 就是仓库根那份（本机 `make deps-up` 与服务器共用同一个文件，不复制以免漂移）
#    - 测试的 compose 与生产不兼容（容器名/卷/网络/端口都要错开），放在仓库根 compose-test.yaml
mkdir -p "$staging/production" "$staging/test"
install -m 644 deploy/production/rust-web-template.service deploy/production/rust-web-template.socket \
    deploy/production/rust-web-template-deps.service "$staging/production/"
install -m 644 compose.yaml "$staging/production/compose.yaml"
install -m 644 deploy/test/rust-web-template-test.service deploy/test/rust-web-template-test.socket \
    deploy/test/rust-web-template-test-deps.service "$staging/test/"
install -m 644 compose-test.yaml "$staging/test/compose.yaml"
install -m 644 migration/src/roles.sql "$staging/"

# 4) 打包
tar -czf "$output" -C "$staging" .

ok "已生成 $(cd "$(dirname "$output")" && pwd)/$(basename "$output")，内容："
tar -tzf "$output"
