#!/usr/bin/env bash
#
# 发布脚本共用的 guard：校验提交、工作区、tag 与版本号。
# 由 release-pack.sh / deploy-*.sh 在仓库根目录 source，不是独立命令。
#
# 环境变量：
#   EXPECTED_COMMIT  要绑定的目标提交（完整 SHA）；设置后必须等于 HEAD
#   ALLOW_UNTAGGED   test 环境设为 1 时允许不在 tag 上，但必须同时有 EXPECTED_COMMIT
#   DEPLOY_SSH_KEY   部署私钥路径（可选）
#   DEPLOY_KNOWN_HOSTS 主机指纹文件（可选）
#   DEPLOY_SSH_BATCH_MODE 设为 1 时禁用交互式认证
#   DEPLOY_USER      主机串没有 user@ 时补上的登录用户（可选）
#
# 成功时设置：
#   RELEASE_COMMIT  完整提交 SHA
#   RELEASE_SHORT   12 位短哈希
#   RELEASE_TAG     精确匹配的 tag；免 tag 时为空
#   RELEASE_LABEL   tag 或 test-<sha12>，用于日志与构建记录

release_print_error() {
    local first=1 line
    while IFS= read -r line; do
        if [ "$first" = "1" ]; then
            printf '✗ 错误：%s\n' "$line" >&2
            first=0
        else
            printf '  %s\n' "$line" >&2
        fi
    done <<<"$*"
}

release_workspace_version() {
    awk '
        $0 == "[workspace.package]" { in_section = 1; next }
        /^\[/ { in_section = 0 }
        in_section && /^version[[:space:]]*=/ {
            gsub(/"/, "", $3)
            print $3
            exit
        }
    ' Cargo.toml
}

# release_guard <production|test>
# 生产：HEAD 必须正好在 tag 上，且 tag 等于 v + workspace 版本（允许预发布版本号）。
# 测试：默认同样要求 tag；ALLOW_UNTAGGED=1 + EXPECTED_COMMIT 可免 tag。
release_guard() {
    local environment=${1:-production}
    local expected=${EXPECTED_COMMIT:-}
    local allow_untagged=${ALLOW_UNTAGGED:-0}
    local head dirty tag version expected_tag

    head=$(git rev-parse HEAD)
    if [ -n "$expected" ] && [ "$head" != "$expected" ]; then
        release_print_error "当前提交 ${head} 与 EXPECTED_COMMIT=${expected} 不一致，拒绝发布。"
        return 1
    fi

    dirty=$(git status --porcelain)
    if [ -n "$dirty" ]; then
        release_print_error "工作区有未提交改动，先提交或清理再发布：
${dirty}"
        return 1
    fi

    tag=$(git describe --tags --exact-match HEAD 2>/dev/null || true)
    if [ -z "$tag" ]; then
        if [ "$environment" = "production" ]; then
            release_print_error "当前提交不在任何 tag 上，不发布未经版本标记的生产代码。
先打版本：make version <major|minor|patch|premajor|preminor|prepatch|prerelease>"
            return 1
        fi
        if [ "$allow_untagged" != "1" ]; then
            release_print_error "当前提交不在任何 tag 上，不发布未经版本标记的代码。
测试环境免 tag 发布需要同时设置 ALLOW_UNTAGGED=1 与 EXPECTED_COMMIT=<sha>。"
            return 1
        fi
        if [ -z "$expected" ]; then
            release_print_error "ALLOW_UNTAGGED=1 时必须设置 EXPECTED_COMMIT，测试发布也必须绑定提交 SHA。"
            return 1
        fi
    elif [ "$environment" = "production" ]; then
        version=$(release_workspace_version)
        if [ -z "$version" ]; then
            release_print_error "读不到 Cargo.toml 的 workspace 版本号，无法校验生产 tag。"
            return 1
        fi
        expected_tag="v${version}"
        if [ "$tag" != "$expected_tag" ]; then
            release_print_error "tag ${tag} 与 workspace 版本不一致（应为 ${expected_tag}），拒绝发布。"
            return 1
        fi
    fi

    RELEASE_COMMIT=$head
    RELEASE_SHORT=${head:0:12}
    RELEASE_TAG=$tag
    if [ -n "$tag" ]; then
        RELEASE_LABEL=$tag
    else
        RELEASE_LABEL="test-${RELEASE_SHORT}"
    fi
}

release_ssh_options() {
    RELEASE_SSH_OPTS=()
    if [ -n "${DEPLOY_SSH_KEY:-}" ]; then
        RELEASE_SSH_OPTS+=(-i "$DEPLOY_SSH_KEY")
    fi
    if [ -n "${DEPLOY_KNOWN_HOSTS:-}" ]; then
        RELEASE_SSH_OPTS+=(
            -o UserKnownHostsFile="$DEPLOY_KNOWN_HOSTS"
            -o StrictHostKeyChecking=yes
        )
    fi
    if [ "${DEPLOY_SSH_BATCH_MODE:-0}" = "1" ]; then
        RELEASE_SSH_OPTS+=(-o BatchMode=yes)
    fi
}

release_normalize_host() {
    local host=$1
    if [ -n "${DEPLOY_USER:-}" ] && [ "${host#*@}" = "$host" ]; then
        host="${DEPLOY_USER}@${host}"
    fi
    printf '%s' "$host"
}
