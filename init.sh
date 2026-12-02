#!/usr/bin/env bash
#
# init.sh —— 把模板初始化为自己的项目，跑完自动删除自身，留下干净的新项目。
#
# 交互输入（直接回车取默认值，默认值即模板当前锚点）：
#   1) 项目名称      kebab-case（如 demo-app），替换 rust-web-template / rust_web_template / Rust Web
#                    Template；回车默认取当前目录名（自动转小写、下划线转 -）
#   2) 项目描述      替换 Cargo.toml、package.json、index.html 里的统一描述句
#   3) 作者名称      替换 your-org（Cargo.toml authors、GitHub issuer、LICENSE 版权行）；
#                    回车默认取 git config user.name
#   4) 作者邮箱      替换 dev@example.com（不受站点域名替换影响）；回车默认取 git config user.email
#   5) 主站域名      前台网站地址，如 https://www.example.com；主域取去掉 www. 后的域名，
#                    后台 / API / OSS 资源 / 测试栈域名全部按模板约定自动从主域派生，结束时输出清单
#   6) 后台初始密码  管理后台 root 账号的初始密码（可留空）；用 server-utils 的 gen-password
#                    重新生成 argon2id 哈希写入种子数据，并同步 it 测试的 ADMIN_PASSWORD
#
# 执行内容：
#   - 全仓文本文件按锚点批量替换（两段式哨兵替换，邮箱与站点/OSS 域名互不误伤）；
#   - deploy/{production,test} 下带项目名的 systemd 单元文件改名；
#   - 删除 README 中的「初始化」标记段与 .git，重新初始化仓库并提交第一条 init commit；
#   - 删除 init.sh 自身。
#
# 用法：bash init.sh [--yes] [--dry-run]
#   --yes      跳过最终确认（输入仍从标准输入读取，配合 printf 管道可全自动）
#   --dry-run  只预览命中的文件与替换规则，不落盘、不动 git、不自删
set -euo pipefail

script_path=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/$(basename "${BASH_SOURCE[0]}")
cd "$(dirname "$script_path")"

# 输出样式：终端上色，管道 / 日志里退化成纯文本（CLICOLOR_FORCE=1 强制上色，NO_COLOR 关闭）
if [ "${CLICOLOR_FORCE:-0}" = "1" ]; then
    use_color=1
elif [ -n "${NO_COLOR:-}" ] || [ ! -t 1 ]; then
    use_color=0
else
    use_color=1
fi
if [ "$use_color" = 1 ]; then
    c_reset=$'\033[0m' c_bold=$'\033[1m' c_dim=$'\033[2m'
    c_cyan=$'\033[36m' c_green=$'\033[32m' c_yellow=$'\033[33m' c_red=$'\033[31m'
else
    c_reset= c_bold= c_dim= c_cyan= c_green= c_yellow= c_red=
fi

say()  { printf '%s\n' "$*"; }
step() { printf '%s==>%s %s\n' "$c_cyan" "$c_reset" "$*"; }
warn() { printf '%s注意：%s %s\n' "$c_yellow" "$c_reset" "$*"; }
die()  { printf '%s✗ 错误：%s %s\n' "$c_red" "$c_reset" "$*" >&2; exit 1; }

# ---- 锚点（模板里所有可替换点都收敛为这些字面量；新增落点请复用，不要造新串） ----
ANCHOR_KEBAB="rust-web-template"
ANCHOR_SNAKE="rust_web_template"
ANCHOR_TITLE="Rust Web Template"
ANCHOR_DESC="Rust + Vue 全栈业务模板：开箱即用的账号体系、RBAC 权限、系统配置与审计日志。"
ANCHOR_AUTHOR="your-org"
ANCHOR_EMAIL="dev@example.com"
ANCHOR_DOMAIN="example.com"
ANCHOR_LICENSE="ByteByteBrew"
# 种子管理员 root 的默认弱口令哈希（明文 123456）；设置了后台初始密码时重新生成替换
ANCHOR_PASSWORD_HASH='$argon2id$v=19$m=19456,t=2,p=1$8TC8kz2KUf0ytBWeFn5CZA$UgL+qvhpeNyijDBfL4A90KjdXOJ7tNP77RrufQhOkgg'
SEED_FILES=(
    migration/src/datas/m20241024_033005_insert_sys_user.rs
    server/it/src/harness/mod.rs
    server/it/tests/auth_flow.rs
)

GREP_PATTERN=(-e "$ANCHOR_KEBAB" -e "$ANCHOR_SNAKE" -e "$ANCHOR_TITLE" -e "$ANCHOR_DESC"
    -e "$ANCHOR_AUTHOR" -e "$ANCHOR_EMAIL" -e "$ANCHOR_DOMAIN" -e "$ANCHOR_LICENSE")

assume_yes=0
dry_run=0
for arg in "$@"; do
    case "$arg" in
        --yes|-y) assume_yes=1 ;;
        --dry-run|-n) dry_run=1 ;;
        -h|--help) sed -n '2,24p' "$script_path" | sed 's/^# \{0,1\}//'; exit 0 ;;
        *) die "未知参数：${arg}（--help 看用法）" ;;
    esac
done

# ---- 交互输入 ----
ask() { # ask <提示> <默认值>；结果写全局 reply
    local tip=$1 def=$2 val cur=
    [ -t 0 ] && cur="-e"
    printf '%s?%s %s' "$c_bold$c_cyan" "$c_reset" "$tip"
    [ -n "$def" ] && printf ' %s[%s]%s' "$c_dim" "$def" "$c_reset"
    printf '：'
    IFS= read $cur val || val=""
    val=${val#"${val%%[![:space:]]*}"}
    val=${val%"${val##*[![:space:]]}"}
    reply=${val:-$def}
}

# 描述/作者里去掉容易破坏 JSON / HTML / perl 替换的字符
sanitize_text() {
    printf '%s' "$1" | tr -d '"<>\\&$`'"'"''
}

ask_secret() { # ask_secret <提示>；不回显，结果写全局 reply
    local tip=$1 val
    printf '%s?%s %s：' "$c_bold$c_cyan" "$c_reset" "$tip"
    IFS= read -r -s val || val=""
    printf '\n'
    reply=$val
}

# 默认项目名 = 当前目录名规范化（转小写、下划线转 -、去非法字符与首尾 -）；不可用时回退模板占位
default_name=$(basename "$PWD" | tr 'A-Z_' 'a-z-' | tr -cd 'a-z0-9-')
default_name=${default_name##-}
default_name=${default_name%%-}
if ! [[ $default_name =~ ^[a-z][a-z0-9]*(-[a-z0-9]+)*$ ]] || [ "${#default_name}" -gt 40 ]; then
    default_name=$ANCHOR_KEBAB
fi
# 作者/邮箱默认取 git 身份；缺失时回退模板占位
git_name=$(git config --get user.name 2>/dev/null || true)
git_mail=$(git config --get user.email 2>/dev/null || true)
default_author=$(sanitize_text "${git_name:-$ANCHOR_AUTHOR}")
default_email=${git_mail:-$ANCHOR_EMAIL}

say "${c_bold}rust-web-template 初始化${c_reset} ${c_dim}（回车取默认值；--dry-run 可先预览）${c_reset}"

name=""
while :; do
    ask "项目名称（小写字母开头，kebab-case；回车取当前目录名）" "$default_name"
    name=$reply
    if [[ $name =~ ^[a-z][a-z0-9]*(-[a-z0-9]+)*$ ]] && [ "${#name}" -le 40 ]; then
        break
    fi
    warn "项目名需匹配 ^[a-z][a-z0-9]*(-[a-z0-9]+)* 且不超过 40 字符"
done

desc=""
while :; do
    ask "项目描述（用于 package.json / index.html / Cargo.toml）" "$ANCHOR_DESC"
    desc=$(sanitize_text "$reply")
    [ -n "$desc" ] || { warn "描述不能为空"; continue; }
    break
done

author=""
while :; do
    ask "作者名称（GitHub org / LICENSE 版权行${git_name:+，回车取 git 身份}）" "$default_author"
    author=$(sanitize_text "$reply")
    [ -n "$author" ] || { warn "作者名称不能为空"; continue; }
    break
done

email=""
while :; do
    ask "作者邮箱${git_mail:+（回车取 git 身份）}" "$default_email"
    email=$reply
    [[ $email =~ ^[A-Za-z0-9._%+-]+@[A-Za-z0-9-]+(\.[A-Za-z0-9-]+)+$ ]] && break
    warn "邮箱格式不正确，例如 team@acme.dev"
done

web_url=""
while :; do
    ask "主站域名（前台网站地址，协议+域名，不带路径/端口）" "https://www.$ANCHOR_DOMAIN"
    web_url=$reply
    [[ $web_url =~ ^https?://[A-Za-z0-9-]+(\.[A-Za-z0-9-]+)+$ ]] && break
    warn "示例：https://www.acme.dev 或 https://acme.dev（不要带路径和端口）"
done

admin_password=""
while :; do
    ask_secret "后台初始密码（root 账号，6-64 位，仅字母数字与 !@#%^&*+=._:-；直接回车保持默认 123456）"
    admin_password=$reply
    [ -z "$admin_password" ] && break
    if [[ $admin_password =~ ^[A-Za-z0-9!@#%^\&*+=._:-]{6,64}$ ]]; then
        break
    fi
    warn "密码格式不符合要求，请重新输入"
done

web_host=${web_url#*://}
# 主域 = 主站域名去掉 www. 前缀；其余域名一律按模板约定从主域派生（见结尾清单）
base_domain=${web_host#www.}

# 标题形态：demo-app → Demo App
new_title=$(awk -v s="$name" 'BEGIN {
    n = split(s, a, "-"); out = ""
    for (i = 1; i <= n; i++)
        out = out (i > 1 ? " " : "") toupper(substr(a[i], 1, 1)) substr(a[i], 2)
    print out
}')
new_snake=${name//-/_}

web_diff=0
[ "$web_host" != "www.$base_domain" ] && web_diff=1

[ "$web_url" = "https://$web_host" ] || warn "前台站点不是 https：模板站点默认按 https 配置（nginx、VITE_*、邮件链接），差异要自己核对"
if [ "$web_diff" = 1 ]; then
    warn "主站用了非常规域名 ${web_host}：派生域名会挂在它下面（如 admin.${base_domain}），请确认可控该域 DNS"
fi

say ""
say "${c_bold}替换计划${c_reset}"
printf '  %s\n' \
    "项目名称   $ANCHOR_KEBAB → $name" \
    "（下划线） $ANCHOR_SNAKE → $new_snake" \
    "（显示名） $ANCHOR_TITLE → $new_title" \
    "项目描述   … → ${desc:0:48}" \
    "作者       $ANCHOR_AUTHOR → $author" \
    "邮箱       $ANCHOR_EMAIL → $email" \
    "站点主域   $ANCHOR_DOMAIN → ${base_domain}（后台/API/OSS/测试栈自动派生）" \
    "前台站点   www.$base_domain → $web_host" \
    "初始密码   $( [ -n "$admin_password" ] && echo '按输入写入种子数据（argon2id 重新生成）' || echo '未设置，保持默认弱口令 123456' )" \
    "附带处理   deploy/ 单元文件改名、README 初始化段落删除、git 重建（init commit 不含本脚本）、删除 init.sh"

# ---- 收集命中文件 ----
files=()
while IFS= read -r line; do
    [ -n "$line" ] && files+=("$line")
done < <(grep -rlI "${GREP_PATTERN[@]}" \
    --exclude-dir=target --exclude-dir=node_modules --exclude-dir=.git \
    --exclude-dir=book --exclude=init.sh . | sort)

hit_count=${#files[@]}
[ "$hit_count" -gt 0 ] || die "没有任何文件命中锚点，确认在模板仓库根目录执行？"
say ""
say "${c_dim}命中 ${hit_count} 个文件（示例前 8 个）：${c_reset}"
printf '  %s\n' "${files[@]:0:8}"
[ "$hit_count" -gt 8 ] && printf '  %s… 其余 %d 个省略%s\n' "$c_dim" $((hit_count - 8)) "$c_reset"

if [ "$dry_run" = 1 ]; then
    say ""
    say "${c_yellow}dry-run：未做任何修改${c_reset}"
    exit 0
fi

if [ "$assume_yes" != 1 ]; then
    printf '%s确认执行以上替换并重建 git 仓库？[y/N]%s ' "$c_bold" "$c_reset"
    IFS= read -r ans || ans=""
    [ "$ans" = "y" ] || [ "$ans" = "Y" ] || { say "已取消，未修改任何文件"; exit 0; }
fi

# ---- 1) 批量替换（锚点 → \x01KIND\x01 哨兵 → 最终值，两段式避免邮箱/域名互伤） ----
step "替换 $hit_count 个文件"
A_KEBAB=$ANCHOR_KEBAB A_SNAKE=$ANCHOR_SNAKE A_TITLE=$ANCHOR_TITLE A_DESC=$ANCHOR_DESC \
A_AUTHOR=$ANCHOR_AUTHOR A_EMAIL=$ANCHOR_EMAIL A_DOMAIN=$ANCHOR_DOMAIN A_LICENSE=$ANCHOR_LICENSE \
NEW_NAME=$name NEW_SNAKE=$new_snake NEW_TITLE=$new_title NEW_DESC=$desc \
NEW_AUTHOR=$author NEW_EMAIL=$email NEW_BASE=$base_domain NEW_WEBHOST=$web_host \
WEB_DIFF=$web_diff YEAR=$(date +%Y) \
perl -i -0777 -pe '
    my $S = "\x01";
    my @a = (
        [$ENV{A_KEBAB},   $S . "NAME" . $S],
        [$ENV{A_SNAKE},   $S . "SNAKE" . $S],
        [$ENV{A_TITLE},   $S . "TITLE" . $S],
        [$ENV{A_EMAIL},   $S . "EMAIL" . $S],
        [$ENV{A_AUTHOR},  $S . "AUTHOR" . $S],
        [$ENV{A_LICENSE}, $S . "AUTHOR" . $S],
        [$ENV{A_DESC},    $S . "DESC" . $S],
        [$ENV{A_DOMAIN},  $S . "BASE" . $S],
    );
    push @a, ["www.$S" . "BASE" . $S,   $S . "WEBHOST" . $S]   if $ENV{WEB_DIFF};
    for my $p (@a) {
        my ($o, $n) = @$p;
        s/\Q$o\E/$n/g;
    }
    s/Copyright \d{4} ($S(?:AUTHOR)$S)/Copyright $ENV{YEAR} $1/;
    my %f = (
        NAME      => $ENV{NEW_NAME},     SNAKE     => $ENV{NEW_SNAKE},
        TITLE     => $ENV{NEW_TITLE},    DESC      => $ENV{NEW_DESC},
        EMAIL     => $ENV{NEW_EMAIL},    AUTHOR    => $ENV{NEW_AUTHOR},
        BASE      => $ENV{NEW_BASE},     WEBHOST   => $ENV{NEW_WEBHOST},
    );
    for my $k (sort keys %f) {
        my $needle = $S . $k . $S;
        s/\Q$needle\E/$f{$k}/g;
    }
' "${files[@]}"

# ---- 2) 带项目名的单元文件改名 ----
step "重命名 deploy/ 单元文件"
for f in deploy/production/"$ANCHOR_KEBAB"* deploy/test/"$ANCHOR_KEBAB"*; do
    [ -e "$f" ] || continue
    nf=${f//"$ANCHOR_KEBAB"/$name}
    if [ "$f" != "$nf" ]; then
        mv "$f" "$nf"
        say "  $f → $nf"
    fi
done

# ---- 3) 删除 README 的初始化说明段（标记块，init 后即失效） ----
perl -i -0777 -pe 's/\n<!-- INIT-DOC-BEGIN -->.*?<!-- INIT-DOC-END -->\n//s' README.md

# ---- 4) 后台初始密码：重新生成种子哈希并同步 it 测试 ----
admin_password_applied=0
if [ -n "$admin_password" ]; then
    step "设置后台初始密码（argon2id 重新生成）"
    seed_hash=$(CARGO_NET_OFFLINE=true GEN_PASSWORD="$admin_password" cargo run -q --offline -p server-utils --bin gen-password 2>/dev/null || true)
    if [ -z "$seed_hash" ]; then
        warn "哈希生成失败（PATH 里没有 cargo 或离线构建失败），种子保持默认弱口令；请首次登录后立即修改"
    else
        # 种子哈希只改 migration；harness 的 APP_USER_PASSWORD_HASH 是 it 测试专用（明文仍为
        # 123456，account_flow 等用例依赖它登录），必须保持原样，只修掉过时的注释说法
        OLD_HASH=$ANCHOR_PASSWORD_HASH NEW_HASH=$seed_hash \
            perl -i -0777 -pe 's/\Q$ENV{OLD_HASH}\E/$ENV{NEW_HASH}/g' "${SEED_FILES[0]}"
        NEW_PASS=$admin_password \
            perl -i -0777 -pe 's/const ADMIN_PASSWORD: &str = "123456";/const ADMIN_PASSWORD: &str = "$ENV{NEW_PASS}";/g' "${SEED_FILES[2]}"
        perl -i -0777 -pe 's/，与种子管理员同一串）/）/g; s/（与种子管理员同一串 argon2 哈希）//g' "${SEED_FILES[1]}"
        admin_password_applied=1
        say "  种子哈希、it 测试 ADMIN_PASSWORD 与相关注释已更新（it 专用 App 用户哈希保持不变）"
    fi
fi

# ---- 5) 残留自检 ----
left=$( { grep -rlI "${GREP_PATTERN[@]}" \
        --exclude-dir=target --exclude-dir=node_modules --exclude-dir=.git \
        --exclude-dir=book --exclude=init.sh . 2>/dev/null || true; } \
    | wc -l | tr -d ' ')
if [ "$left" != "0" ]; then
    warn "仍有 $left 个文件包含锚点字样（输入取了默认值时属正常），可复查：grep -rI '$ANCHOR_KEBAB' --exclude-dir=target ."
fi

# ---- 6) 自删（bash 已持有脚本 fd，删除后继续执行安全；先删再提交，init commit 才干净） ----
step "删除 init.sh"
rm -f "$script_path"

# ---- 7) 重建 git 仓库 ----
if command -v git >/dev/null 2>&1; then
    if [ -d .git ]; then
        step "删除旧 .git"
        rm -rf .git
    fi
    step "git init 并提交第一条 init commit"
    git init -q -b main 2>/dev/null || { git init -q; git symbolic-ref HEAD refs/heads/main; }
    git add -A
    [ -n "$(git config --get user.name || true)" ] || git config user.name "$author"
    [ -n "$(git config --get user.email || true)" ] || git config user.email "$email"
    git commit -q -m "init: $name"
    say "  $(git log --oneline -1)；工作区状态：$(git status --porcelain | wc -l | tr -d ' ') 个未提交变更"
else
    warn "没找到 git，跳过仓库重建；装好后自行 git init -b main && git add -A && git commit"
fi

say ""
say "${c_green}${c_bold}✔ 初始化完成：${new_title}（${name}）${c_reset}"
say "  描述: $desc"
say ""
say "${c_bold}派生域名清单${c_reset}${c_dim}（DNS 解析、证书、nginx 站点与 CDN 回源请按此配置，详见 docs/src/operations/domains.md 与 oss-cdn.md）${c_reset}"
printf '  %-20s %s\n' \
    "主站（前台）"     "$web_host" \
    "管理后台"         "admin.$base_domain" \
    "API"              "api.$base_domain" \
    "OSS 资源 CDN"     "resource.$base_domain" \
    "OSS 资源 CDN（测试）" "resource-test.$base_domain"
printf '  %-20s %s\n' "测试栈" "test.$base_domain / admin-test.$base_domain / api-test.$base_domain"
say ""
say "下一步："
say "  1. pnpm install && make deps-up && make run-server   # 前端依赖、数据库与后端"
if [ "$admin_password_applied" = 1 ]; then
    say "  2. 后台 root 初始密码已按你的输入写入种子数据（it 测试 ADMIN_PASSWORD 已同步）"
else
    say "  2. 改掉内置 root 账号密码（种子仍为弱口令 123456）"
fi
say "  3. 补齐三类 CHANGE_ME 密钥，只注入到服务器 /etc/${name}.env，不要写回仓库（见 docs/src/operations/env-config.md）："
say "       jwt_secret；s3 的 access_key_id / secret_access_key / bucket / cdn_auth.key；SMTP 授权码（verification.smtp_config.password）"
say "  4. git remote add origin <你的仓库> && git push -u origin main"
