#!/usr/bin/env bash
#
# 服务器执行：落位发布包，并在重启前执行数据库迁移
# 对应 docs/src/operations/deploy.md「首次部署」第 5、6 步与「日常发布」。
# 首次部署第 5 步用 --skip-migrate --skip-roles --no-restart 只落位单元与 compose，
# 好让依赖单元 / socket 单元能先启动；第 6 步再带迁移跑一次。
#
# 装哪一套由**脚本名**决定（同一个发布包里两套都在，见 scripts/release-pack.sh）：
#   deploy-release.sh        → production（默认）
#   deploy-release-test.sh   → test（上传时改名，见 scripts/deploy-backend.sh 与软链 deploy-backend-test.sh）
#
#                     production                      test
#   应用目录          /opt/rust-web-template            /opt/rust-web-template-test
#   环境文件          /etc/rust-web-template.env        /etc/rust-web-template-test.env
#   单元              rust-web-template[-deps].service   rust-web-template-test[-deps].service
#                     rust-web-template.socket           rust-web-template-test.socket（10002）
#   配置文件          application.yaml                 application-test.yaml
#   依赖容器          rust-web-template-postgres         rust-web-template-test-postgres
#   监听/探测端口     10001                            10002
# 测试环境的所有名字都带 -test，两套可以同机共存；落位时把选中的配置文件**改名**为
# application.yaml（release 二进制固定读这个名字），并清掉其它 application-*.yaml。
#
# 用法：sudo bash deploy-release.sh [选项] <rust-web-template-release.tgz>
#   --no-restart    只落位并迁移，不重启（首次部署用，见 deploy.md 首次部署第 7 步）
#   --skip-migrate  跳过数据库迁移
#   --skip-roles    跳过 roles.sql（角色/权限/RLS 同步）
#   --force         旧进程健康探测失败时仍然继续
#
# 环境变量（都是可选的覆盖，默认值按脚本名推导，见上表）：
#   APP_DIR / ENV_FILE / UNIT_PREFIX / APP_PORT / PG_CONTAINER
#   SYSTEMD_DIR  默认 /etc/systemd/system
#   DATABASE_URL 显式指定迁移连接串，优先于 ENV_FILE 与配置文件
#   PG_DATABASE  库名，默认 rust_web_template
#   PG_USER      执行 roles.sql 的账号，默认 root（超级用户）
#   DEPLOY_COMMIT / DEPLOY_VERSION  发布提交与版本标签，仅用于落位日志
#
# 顺序刻意安排为「先迁移、后落位」，迁移或兼容性校验失败时服务器保持原样：
#   1) 解包到 $APP_DIR/.staging
#   2) 用暂存目录里的 rust-web-template-migrate 执行迁移（必须向前兼容，旧进程仍可用）
#   3) 重跑 roles.sql（幂等、单事务）：迁移新建的表要重新授权、RLS 策略要同步
#   4) 探测旧进程 /health，确认迁移没有破坏旧版本
#   5) 备份二进制、迁移工具、resources、单元与 compose 到 .rollback
#   6) 原子替换二进制、同步 resources（并把选中配置落成 application.yaml）、安装单元与 compose
#   7) daemon-reload；socket 端口变了才重启 socket 单元，再按需重启服务并轮询 /health
#      新进程 30 秒内不健康时自动恢复 .rollback；成功时删除备份
set -euo pipefail

restart=1
migrate=1
roles=1
force=0
args=()
while [ $# -gt 0 ]; do
    case "$1" in
        --no-restart) restart=0 ;;
        --skip-migrate) migrate=0 ;;
        --skip-roles) roles=0 ;;
        --force) force=1 ;;
        -h|--help) awk 'NR>1 && /^set -euo pipefail$/{exit} NR>1{print}' "$0"; exit 0 ;;
        -*) echo "错误：未知选项 $1" >&2; exit 1 ;;
        *) args+=("$1") ;;
    esac
    shift
done

package=${args[0]:?用法: sudo bash deploy-release.sh [--no-restart] [--skip-migrate] [--force] <rust-web-template-release.tgz>}

# 环境由脚本名决定：deploy-release-test.sh → test（本机上传时会改成这个名字）
case "$(basename "$0")" in
    *-test*) deploy_env=test ;;
    *) deploy_env=production ;;
esac

# 按环境推导默认值（下面每个都可以用同名环境变量覆盖）
case "$deploy_env" in
    production)
        default_app_dir=/opt/rust-web-template
        default_env_file=/etc/rust-web-template.env
        default_unit_prefix=rust-web-template
        default_port=10001
        default_pg_container=rust-web-template-postgres
        config_name=application.yaml
        ;;
    test)
        default_app_dir=/opt/rust-web-template-test
        default_env_file=/etc/rust-web-template-test.env
        default_unit_prefix=rust-web-template-test
        default_port=10002
        default_pg_container=rust-web-template-test-postgres
        config_name=application-test.yaml
        ;;
    *)
        echo "错误：无法识别的环境（${deploy_env}）" >&2
        exit 1
        ;;
esac

app_dir=${APP_DIR:-$default_app_dir}
systemd_dir=${SYSTEMD_DIR:-/etc/systemd/system}
env_file=${ENV_FILE:-$default_env_file}
unit_prefix=${UNIT_PREFIX:-$default_unit_prefix}
probe_port=${APP_PORT:-$default_port}
pg_container=${PG_CONTAINER:-$default_pg_container}
pg_database=${PG_DATABASE:-rust_web_template}
pg_user=${PG_USER:-root}
docker_cmd=${DOCKER:-docker}
staging="$app_dir/.staging"

# 健康检查（迁移兼容性校验、启动探活、回滚后验证）都依赖 curl。
# 缺 curl 时必须在动手前中止，不能让检查静默通过、把失败当成成功。
if ! command -v curl >/dev/null 2>&1; then
    echo "错误：健康检查需要 curl，请先在服务器安装（Debian/Ubuntu: apt install curl）" >&2
    exit 1
fi

# 本次要落位的配置：发布包里按环境各带一份，落位时统一改名成 application.yaml
config_src="$staging/server/resources/$config_name"

require_writable() {
    if [ ! -w "$1" ] && [ ! -w "$(dirname "$1")" ]; then
        echo "错误：$1 不可写，请用 sudo 执行" >&2
        exit 1
    fi
}

# 从 systemd 的 EnvironmentFile 里取单个变量，不 source（避免密码里的特殊字符被执行）
read_env_value() {
    local key=$1 file=$2 line value
    [ -r "$file" ] || return 1
    line=$(grep -E "^[[:space:]]*${key}[[:space:]]*=" "$file" | tail -n1) || return 1
    [ -n "$line" ] || return 1
    value=${line#*=}
    value=${value#\"}; value=${value%\"}
    printf '%s' "$value"
}

probe_health() {
    curl -fsS --max-time 5 "http://127.0.0.1:${probe_port}/health" >/dev/null 2>&1
}

wait_for_health() {
    local attempts=${1:-30} i
    for ((i = 1; i <= attempts; i++)); do
        if probe_health; then
            return 0
        fi
        sleep 1
    done
    return 1
}

rollback_dir="$app_dir/.rollback"
rollback_needed=0
old_service_active=0
service_restarted=0

backup_current() {
    local item unit
    rm -rf "$rollback_dir"
    mkdir -p "$rollback_dir/app/server" "$rollback_dir/systemd"

    for item in rust-web-template-server rust-web-template-migrate compose.yaml; do
        if [ -e "$app_dir/$item" ]; then
            cp -a "$app_dir/$item" "$rollback_dir/app/$item"
        fi
    done
    if [ -d "$app_dir/server/resources" ]; then
        cp -a "$app_dir/server/resources" "$rollback_dir/app/server/resources"
    fi
    for unit in "$unit_prefix-deps.service" "$unit_prefix.socket" "$unit_prefix.service"; do
        if [ -e "$systemd_dir/$unit" ]; then
            cp -a "$systemd_dir/$unit" "$rollback_dir/systemd/$unit"
        fi
    done
}

restore_rollback() {
    local item restored=0
    [ -d "$rollback_dir" ] || { echo "错误：没有可用的 .rollback 备份" >&2; return 1; }

    if [ -f "$rollback_dir/app/rust-web-template-server" ]; then
        install -m 755 "$rollback_dir/app/rust-web-template-server" "$app_dir/rust-web-template-server.new"
        mv "$app_dir/rust-web-template-server.new" "$app_dir/rust-web-template-server"
        restored=1
    fi
    if [ -f "$rollback_dir/app/rust-web-template-migrate" ]; then
        install -m 755 "$rollback_dir/app/rust-web-template-migrate" "$app_dir/rust-web-template-migrate.new"
        mv "$app_dir/rust-web-template-migrate.new" "$app_dir/rust-web-template-migrate"
    fi
    if [ -d "$rollback_dir/app/server/resources" ]; then
        rm -rf "$app_dir/server/resources"
        mkdir -p "$app_dir/server"
        cp -a "$rollback_dir/app/server/resources" "$app_dir/server/resources"
    fi
    if [ -f "$rollback_dir/app/compose.yaml" ]; then
        install -m 644 "$rollback_dir/app/compose.yaml" "$app_dir/compose.yaml"
    fi
    for item in "$unit_prefix-deps.service" "$unit_prefix.socket" "$unit_prefix.service"; do
        if [ -f "$rollback_dir/systemd/$item" ]; then
            install -m 644 "$rollback_dir/systemd/$item" "$systemd_dir/$item"
        fi
    done

    if [ "$restored" -eq 0 ]; then
        echo "错误：.rollback 中没有旧二进制，首次部署失败无法自动回退" >&2
        return 1
    fi

    command -v systemctl >/dev/null 2>&1 || return 0
    systemctl daemon-reload
    if [ "$old_service_active" -eq 1 ]; then
        if systemctl cat "$unit_prefix.socket" >/dev/null 2>&1; then
            systemctl restart "$unit_prefix.socket" || true
        fi
        systemctl restart "$unit_prefix.service" || return 1
        systemctl is-active --quiet "$unit_prefix.service" || return 1
        wait_for_health || return 1
    else
        systemctl stop "$unit_prefix.service" >/dev/null 2>&1 || true
    fi
}

on_exit() {
    local status=$?
    trap - EXIT
    if [ "$status" -ne 0 ] && [ "$rollback_needed" -eq 1 ]; then
        echo "部署失败，使用 $rollback_dir 自动回退..." >&2
        if restore_rollback; then
            echo "已恢复上一份二进制、资源与单元，服务探活正常" >&2
        else
            echo "自动回退失败或回退后仍不健康，现场保留在 $rollback_dir，请人工处理" >&2
        fi
    fi
    exit "$status"
}

# 取连接串里的密码：postgres://user:pass@host:port/db（密码里可能含 @ 或 :）
url_password() {
    local rest=${1#*://}
    rest=${rest%@*}
    case "$rest" in
        *:*) printf '%s' "${rest#*:}" ;;
        *) printf '' ;;
    esac
}

# 从 application.yaml 的 <section> 块里取 url
yaml_url() {
    awk -v section="$1" '
        $0 ~ "^" section ":" { inblock = 1; next }
        inblock && /url:/ {
            line = $0
            sub(/^[^"]*"/, "", line)
            sub(/".*$/, "", line)
            print line
            exit
        }
    ' "$2"
}

# 取 roles.sql 里 v_<role>_password 的字面量
sql_password() {
    grep -oE "v_$1_password TEXT := '[^']*'" "$2" | head -n1 | sed -E "s/.*:= '(.*)'/\1/"
}

# 取连接串里的 host:port（postgres://user:pass@host:port/db，密码里可能含 @ 或 :）
url_host_port() {
    local rest=${1#*://}
    rest=${rest##*@}
    rest=${rest%%/*}
    case "$rest" in
        *:*) printf '%s' "$rest" ;;
        *) printf '%s:5432' "$rest" ;;
    esac
}

# 库连不上时 sqlx 只抛 PoolTimedOut，看不出是依赖没起还是连接串写错，
# 所以迁移前先探一次 TCP，把话说清楚
check_database_reachable() {
    local host_port host port
    host_port=$(url_host_port "$1")
    host=${host_port%%:*}
    port=${host_port##*:}

    if timeout 5 bash -c "exec 3<>/dev/tcp/${host}/${port}" 2>/dev/null; then
        return 0
    fi

    echo "错误：迁移连接串指向 ${host}:${port}，但该端口连不上（依赖没起来，或地址/端口写错）。" >&2
    echo "      ${deploy_env} 环境的依赖由 ${unit_prefix}-deps.service 拉起，首次部署要先走落位→起依赖→再迁移：" >&2
    echo "        sudo bash $0 --skip-migrate --skip-roles --no-restart $package" >&2
    echo "        sudo systemctl enable --now ${unit_prefix}-deps.service" >&2
    exit 1
}

# roles.sql 会 ALTER ROLE 改密码：
# 若文件里的密码和应用连接串不一致，重跑会把线上角色密码改回文件里的值，应用随即连不上
check_role_passwords() {
    local roles_file=$1 yaml=$2 role sql_pw url url_pw
    for role in admin customer guest; do
        sql_pw=$(sql_password "$role" "$roles_file")
        [ -n "$sql_pw" ] || continue
        url=$(read_env_value "APP__${role^^}_DATABASE__URL" "$env_file" || true)
        [ -n "$url" ] || url=$(yaml_url "${role}_database" "$yaml" || true)
        [ -n "$url" ] || continue
        url_pw=$(url_password "$url")
        [ -n "$url_pw" ] || continue
        if [ "$sql_pw" != "$url_pw" ]; then
            echo "错误：roles.sql 里 $role 的密码与 APP__${role^^}_DATABASE__URL 不一致。" >&2
            echo "      重跑 roles.sql 会把 $role 的密码改成文件里的值（应用会连不上）。" >&2
            echo "      请先统一两处密码；确认要以 roles.sql 为准请加 --force。" >&2
            exit 1
        fi
    done
}

# 发布包里的二进制必须是本机能跑的 Linux ELF：在 macOS 上直接打包会带上 Mach-O，
# 不拦的话要等到执行迁移时才报 "Exec format error"，白跑一半流程。
check_binary_arch() {
    local expected magic machine
    case "$(uname -m)" in
    x86_64 | amd64) expected=3e00 ;;  # EM_X86_64
    aarch64 | arm64) expected=b700 ;; # EM_AARCH64
    *) return 0 ;;
    esac
    for bin in "$@"; do
        [ -f "$bin" ] || { echo "错误：发布包里缺少 $(basename "$bin")" >&2; exit 1; }
        magic=$(od -An -tx1 -N4 "$bin" | tr -d ' \n')
        machine=$(od -An -tx1 -j18 -N2 "$bin" | tr -d ' \n')
        if [ "$magic" != "7f454c46" ]; then
            echo "错误：$(basename "$bin") 不是 Linux ELF —— 打包机多半直接跑了本机 cargo build（产物是 macOS 的 Mach-O）。" >&2
            echo "      请在本机用 bash scripts/release-pack.sh 交叉编译后重新上传。" >&2
            exit 1
        fi
        if [ "$machine" != "$expected" ]; then
            echo "错误：$(basename "$bin") 的架构与本机（$(uname -m)）不一致（e_machine=${machine}）。" >&2
            echo "      请在打包机按服务器架构设置 TARGET 重新打包。" >&2
            exit 1
        fi
    done
}

[ -f "$package" ] || { echo "错误：找不到发布包 $package" >&2; exit 1; }
require_writable "$app_dir"
require_writable "$systemd_dir"

# 1) 解包到暂存目录
rm -rf "$staging"
mkdir -p "$staging"
tar -xzf "$package" -C "$staging"

# 本次要落位的配置必须存在：release 二进制固定读 application.yaml，选错环境就没有配置可用
[ -f "$config_src" ] || {
    echo "错误：发布包里缺少 server/resources/${config_name}（$deploy_env 需要它）" >&2
    exit 1
}

# 二进制能不能在本机跑，赶在动数据库之前确认
check_binary_arch "$staging/rust-web-template-server" "$staging/rust-web-template-migrate"

# 2) 数据库迁移：必须在重启前完成，新版本依赖迁移后的结构
database_url=${DATABASE_URL:-}
if [ -z "$database_url" ] && [ "$migrate" -eq 1 ]; then
    database_url=$(read_env_value APP__ROOT_DATABASE__URL "$env_file" || true)
    # 迁移连接串兜底取本次落位配置里的 root 直连串：测试环境因此不必在 env 文件里再抄一遍 URL
    if [ -z "$database_url" ]; then
        database_url=$(yaml_url root_database "$config_src" || true)
    fi
    if [ -z "$database_url" ]; then
        echo "错误：没有数据库连接串。请在 $env_file 配置 APP__ROOT_DATABASE__URL、用 DATABASE_URL=... 传入，或在 $config_name 里配 root_database.url" >&2
        exit 1
    fi
fi

if [ "$migrate" -eq 1 ]; then
    check_database_reachable "$database_url"
    echo "执行数据库迁移（向前兼容；迁移后旧进程继续服务）..."
    DATABASE_URL="$database_url" "$staging/rust-web-template-migrate" up
else
    echo "提示：--skip-migrate，跳过数据库迁移" >&2
fi

# 3) 角色/权限/RLS 同步：迁移新建的表需要重新授权，脚本幂等（先清后授）
if [ "$roles" -eq 1 ]; then
    roles_file="$staging/roles.sql"
    [ -f "$roles_file" ] || { echo "错误：发布包里缺少 roles.sql" >&2; exit 1; }
    [ "$force" -eq 1 ] || check_role_passwords "$roles_file" "$config_src"
    if command -v "$docker_cmd" >/dev/null 2>&1; then
        echo "同步角色与权限（roles.sql，幂等、单事务）..."
        "$docker_cmd" exec -i "$pg_container" \
            psql -U "$pg_user" -d "$pg_database" -1 -v ON_ERROR_STOP=1 < "$roles_file"
    else
        echo "错误：没有 ${docker_cmd}，无法在容器内执行 roles.sql；可用 --skip-roles 跳过" >&2
        exit 1
    fi
else
    echo "提示：--skip-roles，跳过 roles.sql" >&2
fi


# 4) 兼容性检查：旧进程仍在跑，迁移后必须还能正常工作
if systemctl is-active --quiet "$unit_prefix.service" 2>/dev/null; then
    old_service_active=1
    if probe_health; then
        echo "旧进程 /health 正常，迁移向前兼容"
    elif [ "$force" -eq 1 ]; then
        echo "警告：旧进程 /health 探测失败，--force 继续重启" >&2
    else
        echo "错误：迁移后旧进程 /health 探测失败。服务器未被改动（二进制、单元、compose 都还是旧的）。" >&2
        echo "旧版本仍在运行，排查后可重跑；确认要继续请加 --force。" >&2
        exit 1
    fi
fi

# 5) 备份当前版本：二进制、迁移工具、resources、单元与 compose 都放进 .rollback。
#    回退只恢复运行时文件，不执行数据库 down（迁移必须向前兼容）。
backup_current
rollback_needed=1
trap on_exit EXIT

# 6) 落位：mv 是 rename，运行中的旧进程继续用旧 inode；
#    直接覆盖正在运行的二进制会报 Text file busy
install -m 755 "$staging/rust-web-template-server" "$app_dir/rust-web-template-server.new"
mv "$app_dir/rust-web-template-server.new" "$app_dir/rust-web-template-server"
install -m 755 "$staging/rust-web-template-migrate" "$app_dir/rust-web-template-migrate.new"
mv "$app_dir/rust-web-template-migrate.new" "$app_dir/rust-web-template-migrate"

# 同步 resources（只覆盖同名文件，不清空目标目录）
mkdir -p "$app_dir/server/resources"
cp -a "$staging/server/resources/." "$app_dir/server/resources/"

# 配置落位：release 二进制固定读 server/resources/application.yaml，所以把本次选中的那份
# 改名落位；同时清掉随包带过来的其它 application-*.yaml，避免服务器上两份并存、改错文件。
if [ "$config_name" != "application.yaml" ]; then
    install -m 644 "$config_src" "$app_dir/server/resources/application.yaml"
fi
rm -f "$app_dir/server/resources/application-dev.yaml" \
      "$app_dir/server/resources/application-test.yaml"

# 安装单元与依赖编排（幂等，每次都刷新；test 的单元名带 -test）
install -m 644 \
    "$staging/$deploy_env/$unit_prefix-deps.service" \
    "$staging/$deploy_env/$unit_prefix.socket" \
    "$staging/$deploy_env/$unit_prefix.service" \
    "$systemd_dir/"
install -m 644 "$staging/$deploy_env/compose.yaml" "$app_dir/compose.yaml"

# 单元以 User=rust-web-template 运行；账户不存在时 systemd 会在 exec 前失败（status=217/USER），
# 表现为服务反复 auto-restart。这里提前提示，省得排查到服务日志才发现。
if ! id -u rust-web-template >/dev/null 2>&1; then
    echo "警告：系统里没有 rust-web-template 用户，$unit_prefix.service 会以 217/USER 启动失败。" >&2
    echo "      请先执行：sudo useradd --system --no-create-home --shell /usr/sbin/nologin rust-web-template" >&2
fi

# 7) 刷新 systemd 并按需重启
if command -v systemctl >/dev/null 2>&1; then
    systemctl daemon-reload
else
    echo "提示：未找到 systemctl，跳过 daemon-reload" >&2
fi

if [ "$restart" -eq 1 ]; then
    # 监听端口由 socket 单元决定：单元刚被刷新时，只有重启 socket 单元才会重新 bind。
    # 端口没变就不动它 —— socket activation 的意义就是重启期间端口不关闭，别白丢这个性质。
    if systemctl cat "$unit_prefix.socket" >/dev/null 2>&1; then
        wanted_listen=$(sed -n 's/^ListenStream=\([0-9]\{1,\}\)$/\1/p' \
            "$staging/$deploy_env/$unit_prefix.socket" | head -n1)
        current_listen=$(systemctl show -p Listen --value "$unit_prefix.socket" 2>/dev/null \
            | sed -n 's/.*:\([0-9]\{1,\}\) (Stream).*/\1/p' | head -n1)
        if [ -n "$wanted_listen" ] && [ "$wanted_listen" != "$current_listen" ]; then
            echo "socket 监听端口 ${current_listen:-未知} → ${wanted_listen}，重启 $unit_prefix.socket"
            systemctl restart "$unit_prefix.socket"
        fi
    fi

    if systemctl cat "$unit_prefix.service" >/dev/null 2>&1; then
        systemctl restart "$unit_prefix.service"
        service_restarted=1
        echo "已重启 $unit_prefix.service"
        if ! systemctl is-active --quiet "$unit_prefix.service"; then
            echo "错误：$unit_prefix.service 未处于 active 状态" >&2
            exit 1
        fi
        if ! wait_for_health 30; then
            echo "错误：新进程 30 秒内 /health 未恢复" >&2
            exit 1
        fi
        echo "新进程 /health 检查通过"
    else
        echo "提示：$unit_prefix.service 未安装，跳过重启（首次部署见 docs/src/operations/deploy.md 第 7 步）" >&2
    fi
fi

if [ "$restart" -eq 0 ] || [ "$service_restarted" -eq 0 ]; then
    echo "提示：本次没有启动新进程，保留 $rollback_dir 供手工回退" >&2
else
    rollback_needed=0
    rm -rf "$rollback_dir"
fi

echo "落位完成（${deploy_env}）：$app_dir/rust-web-template-server"
echo "  配置：server/resources/$config_name → server/resources/application.yaml"
echo "  单元：$unit_prefix.service / $unit_prefix.socket / $unit_prefix-deps.service（端口 ${probe_port}）"
echo "  迁移工具：$app_dir/rust-web-template-migrate"
echo "  发布：${DEPLOY_VERSION:-未知版本}（${DEPLOY_COMMIT:-未知提交}）"
