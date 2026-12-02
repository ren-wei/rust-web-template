# 项目变量
PROJECT_NAME := rust-web-template
# 环境依赖编排（PostgreSQL + PgBouncer + Redis），应用本体不跑容器
DEPS_COMPOSE_FILE := compose.yaml
MIGRATION_DIR := migration/src
export DATABASE_URL := postgres://root:root@example.com@localhost:5432/rust_web_template
OPENAPI_OUTPUT := $(if $(output),$(output),api-doc/openapi.json)
# 默认在迁移/启动前自动拉起 compose 依赖；连接外部数据库或依赖已在别处启动时用 AUTO_DEPS=0
AUTO_DEPS ?= 1
DEPS_PREREQ := $(if $(filter-out 0,$(AUTO_DEPS)),deps-up,)

# 本地开发环境就绪标记：迁移与角色脚本都没变化时，run-server 不再重复执行
DEV_READY_STAMP := target/dev-ready.stamp
DEV_READY_DIRS := migration/src server/bin/src/bin
# roles.sql 也决定库的形状（授权 / RLS），一并作为标记的输入
DEV_READY_FILES := Cargo.toml Cargo.lock compose.yaml migration/src/roles.sql
DEV_READY_SOURCES := $(DEV_READY_DIRS) $(DEV_READY_FILES) $(shell find $(DEV_READY_DIRS) -type f)

# 裸 `make` 走 default（格式化 + 启动服务）；否则 GNU Make 会选中第一个目标
.DEFAULT_GOAL := default

# ---- 默认任务 ----
default: fmt run-server

# ---- 环境依赖 ----
# 只跑依赖（PostgreSQL + PgBouncer + Redis），应用本体走本地进程
# （开发 `make run-server`，生产 systemd，见 deploy/production/rust-web-template-deps.service）
# --wait 会等所有 healthcheck 通过；容器已在运行且配置未变时只做状态确认，不会重建
deps-up:
	docker compose -f $(DEPS_COMPOSE_FILE) up -d --wait --wait-timeout 180

# 停止依赖（保留数据卷）
deps-down:
	docker compose -f $(DEPS_COMPOSE_FILE) down

# 停止依赖并删除数据卷（会清空本地数据库与缓存数据）
deps-down-v:
	docker compose -f $(DEPS_COMPOSE_FILE) down -v
	@rm -f $(DEV_READY_STAMP)

# 查看依赖状态
deps-ps:
	docker compose -f $(DEPS_COMPOSE_FILE) ps

# 查看依赖日志
deps-logs:
	docker compose -f $(DEPS_COMPOSE_FILE) logs -f

# ---- 本地开发 ----
# 本地一键准备：依赖容器 → 数据库迁移 → 角色/RLS
# 迁移与 roles.sql 没变化时，用 target/dev-ready.stamp 跳过重复执行；
# 数据库卷被清空（deps-down-v）或执行 migrate-down 后标记会自动移除。
# 需要强制重跑时用 make dev-ready-force。
dev-ready: $(DEV_READY_STAMP)

# deps-up 用 order-only：始终确保容器就绪，但标记是最新的时不因此重跑
$(DEV_READY_STAMP): $(DEV_READY_SOURCES) | $(DEPS_PREREQ)
	@echo "==> 开发环境输入有变更：执行迁移 / 角色 / 内置模板"
	@AUTO_DEPS=0 $(MAKE) --no-print-directory dev-ready-run
	@mkdir -p $(dir $@)
	@touch $@

# sync-roles 的依赖链已包含 migrate-up，保持串行
dev-ready-run: sync-roles

dev-ready-force:
	@rm -f $(DEV_READY_STAMP)
	@$(MAKE) --no-print-directory dev-ready

# 运行服务器（前置依赖链会自动完成）
run-server: dev-ready
	cargo run --bin rust-web-template-server

# ---- 数据库迁移 / 角色 / 种子 ----
# 迁移必须有可用的 PostgreSQL；默认自动执行 deps-up
migrate-up: $(DEPS_PREREQ)
	cargo run --bin migration -- up

# run-migration 保留为 migrate-up 的别名，避免两个入口日后行为分叉
run-migration: migrate-up

# 回滚同样需要数据库
migrate-down: $(DEPS_PREREQ)
	cargo run --bin migration -- down
	@rm -f $(DEV_READY_STAMP)

# 本地超级用户连接串：libpq（psql）要求把密码中的 '@' 转义为 %40，与 sqlx 的解析规则不同
SUPERUSER_DATABASE_URL ?= postgres://root:root%40example.com@localhost:5432/rust_web_template
# 直连执行 roles.sql 用（sqlx 语法：密码里的 '@' 不转义）
SYNC_ROLES_URL ?= $(DATABASE_URL)

# 以超级用户执行角色/权限脚本（幂等：先回收再授予；只处理 admin/customer/guest，root 零修改）
# root 是依赖容器实例的超级用户（compose.yaml 的 POSTGRES_USER）；连接别的实例时用 SUPERUSER_DATABASE_URL 覆盖
# -1 单事务：先清后授的过程对业务连接不可见，失败整体回滚（与发布脚本一致）
# 在 PostgreSQL 容器内执行，本机无需安装 psql；容器内走 localhost:5432
# 本机 docker 不可用（例如 WSL 里连不上 Docker Desktop）时自动回落到
# `cargo run -p migration --bin sync-roles`：用 SYNC_ROLES_URL 直连执行，同为单事务
# 前置：依赖容器已启动、迁移已执行。直接执行本目标时依赖链会自动补齐；
# 连接外部数据库且本机没有 Docker 时用 AUTO_DEPS=0（或改用 sync-roles-native）
sync-roles: migrate-up
	@if docker info >/dev/null 2>&1; then \
		echo "==> 通过依赖容器内的 psql 执行 roles.sql"; \
		docker compose -f $(DEPS_COMPOSE_FILE) exec -T postgres \
			psql "$(SUPERUSER_DATABASE_URL)" -1 -v ON_ERROR_STOP=1 -f - < migration/src/roles.sql; \
	else \
		echo "==> 本机 docker 不可用，改用 cargo 直连执行 roles.sql（$(SYNC_ROLES_URL)）"; \
		DATABASE_URL="$(SYNC_ROLES_URL)" cargo run -q -p migration --bin sync-roles; \
	fi

# 强制走直连路径（等价于 sync-roles 的回落分支；本机又没 docker 又没 psql 时用）
# 需要超级用户连接串：SYNC_ROLES_URL=postgres://... make sync-roles-native
sync-roles-native:
	@DATABASE_URL="$(SYNC_ROLES_URL)" cargo run -q -p migration --bin sync-roles

# 生成实体模型文件：先从数据库补齐迁移，保证生成结果对应最新 schema
generate-entity: migrate-up
	cargo run -p migration --bin sea-orm-cli -- generate entity -u $(DATABASE_URL) -o server/model/src/entities --with-serde both --enum-extra-derives utoipa::ToSchema --enum-extra-attributes 'schema(rename_all = "snake_case")','serde(rename_all = "snake_case")'
	@# sea-orm-codegen 1.1.x 会把额外 derive 格式化为 'utoipa :: ToSchema'，统一修正，保证重复执行结果一致
	@perl -pi -e 's/utoipa :: ToSchema/utoipa::ToSchema/g' server/model/src/entities/*.rs && echo "Normalized utoipa::ToSchema derives in generated entities"

# 迁移文件生成通用函数
define check_name_param
	@if [ -z "$(name)" ]; then \
		echo "Error: Please provide a name for the $(1) migration."; \
		echo "Usage: make $(2) name=$(3)"; \
		exit 1; \
	fi
endef

# 生成表结构迁移文件
# 用法: make generate-schema-migration name=table_name
# 例如: make generate-schema-migration name=sys_role
generate-schema-migration:
	$(call check_name_param,schema,generate-schema-migration,table_name)
	sea-orm-cli migrate generate --migration-dir $(MIGRATION_DIR)/schemas create_$(name)

# 生成数据迁移文件
generate-data-migration:
	$(call check_name_param,data,generate-data-migration,insert_default_data)
	sea-orm-cli migrate generate --migration-dir $(MIGRATION_DIR)/datas insert_$(name)

# ---- 生成物 / 客户端 ----
# 生成 OpenAPI 文档
generate-openapi:
	cargo run --bin generate-openapi -- $(OPENAPI_OUTPUT)
	@# 由 openapi.json 生成 api-doc TS 接口文件（对应 api-doc/package.json 的 generate 脚本）
	@cd api-doc && node scripts/generate.ts && cd .. && echo "Generated api-doc TypeScript client from openapi.json"

# ---- 格式化 / 构建 / 测试 ----
# 格式化所有 Rust 代码
fmt:
	cargo fmt --all

# 构建项目
build:
	cargo build --bin rust-web-template-server --release --no-default-features

# 运行测试
test:
	cargo test

# 只跑单元测试（排除 server-it，不依赖 PostgreSQL/Redis）
test-unit:
	cargo test --workspace --exclude server-it

# 集成测试（L2 仓储/DB + L3 HTTP）：测试进程内装配真实 Router + 独立测试库，不 bind 端口
# 需要 `make deps-up` 起的 PostgreSQL/Redis；依赖不可用时用例直接失败
# 环境变量：IT_MODE=shared 直接跑配置里的库（用于审计环境）、IT_REBUILD_TEMPLATE=1 重建模板库
#           IT_KEEP_DB=1 保留本次测试库（默认正常退出自动删库，异常残留下次启动回收）
# --nocapture 让用例输出可见（没设 RUST_LOG 时输出很少）
test-it:
	cargo test -p server-it -- --nocapture

# 同上，但串行执行、打印用例输出（初始化信息较多，适合排查）
test-it-v:
	cargo test -p server-it -- --nocapture --test-threads=1

# 全量：Cargo workspace 测试（含集成测试）
test-all: test-unit test-it

# 清理构建产物
clean:
	cargo clean

# ---- 版本发布 ----
# 递增版本号（后端 workspace + 前端 pnpm 包 + lock，见 scripts/version.sh）
# 只同步版本号、lock、提交和标签；测试与质量检查在发布前手工执行（make test-all）
# 打包发布前的前置动作：make version patch → bash deploy.sh test|prod
# 用法: make version patch / make version minor / make version prerelease preid=rc
#       kind 写在前面也行：make version kind=patch（等价）
#       加 verbose=1 追加 cargo / pnpm 的原始输出
VERSION_KINDS := major minor patch premajor preminor prepatch prerelease
VERSION_KIND := $(or $(kind),$(filter $(VERSION_KINDS),$(MAKECMDGOALS)))

version:
	@if [ -z "$(VERSION_KIND)" ]; then \
		echo "用法: make version <major|minor|patch|premajor|preminor|prepatch|prerelease> [preid=rc]" >&2; \
		exit 1; \
	fi
	bash scripts/version.sh $(VERSION_KIND) $(if $(preid),--preid $(preid),) $(if $(verbose),-v,)

# make version patch 里的 patch 是参数而不是目标，给个空规则兜住
$(VERSION_KINDS):
	@:

# ---- 伪目标 ----
.PHONY: default deps-up deps-down deps-down-v deps-ps deps-logs dev-ready dev-ready-run dev-ready-force run-server migrate-up run-migration migrate-down sync-roles sync-roles-native generate-schema-migration generate-data-migration generate-entity generate-openapi fmt build test test-unit test-it test-it-v test-all clean version $(VERSION_KINDS)
