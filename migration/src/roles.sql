-- ========================================================
-- Rust Web 应用模板数据库角色创建脚本
-- 基于 DATABASE_ROLES_DESIGN.md 设计文档
-- ========================================================
-- 使用说明:
-- 1. 以超级用户 root 身份执行此脚本（依赖容器由 POSTGRES_USER=root 创建，root 即实例超级用户）
-- 2. 执行前请修改下方的密码变量（将 YOUR_*_PASSWORD 替换为实际密码）
-- 3. 建议密码生成命令: openssl rand -base64 32
-- 4. 本脚本只创建/更新 admin、customer、guest：不 CREATE/ALTER/DROP root，
--    不修改 root 的密码与角色属性，也不回收或授予 root 任何权限
--    （root 由依赖容器初始化，见 compose.yaml 的 POSTGRES_USER）
-- ========================================================
-- --------------------------------------------------------
-- 0. 配置变量（请根据实际情况修改）
-- --------------------------------------------------------
-- 注意: 生产环境请使用强密码替换以下占位符
-- admin 密码: 建议 24 位以上
-- customer/guest 密码: 建议 16 位以上
-- root 密码不由本脚本设置：依赖容器由 compose.yaml 的 POSTGRES_PASSWORD 初始化，运维请单独轮换

-- --------------------------------------------------------
-- 1. 清理现有角色（如果存在）
-- --------------------------------------------------------
-- 注意: 生产环境请谨慎执行，会回收现有角色的所有权限（不删除角色）

-- 先清后授，保证脚本可重复执行且结果收敛：
-- 覆盖表、序列、函数、schema、数据库权限及默认权限（ALTER DEFAULT PRIVILEGES）
-- 注意：清理与授权都只针对 admin、customer、guest。
-- root 不在本脚本的处理范围内：不回收、不授予任何权限，也不改动其账号属性或密码。
-- root 的权限完全来自它的超级用户属性（compose.yaml 的 POSTGRES_USER=root）
-- 与业务对象 owner 身份（见 4.1），两者都是隐式全权，显式 GRANT 对它是多余的。

-- 1.0 前置检查：root 必须已存在（本脚本不创建它），且必须是超级用户
DO $$
DECLARE
    v_root_is_super BOOLEAN;
BEGIN
    IF NOT EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'root') THEN
        RAISE EXCEPTION '角色 root 不存在：请先由超级用户创建（依赖容器用 POSTGRES_USER=root 初始化）';
    END IF;
    SELECT rolsuper INTO v_root_is_super FROM pg_roles WHERE rolname = 'root';
    IF NOT v_root_is_super THEN
        RAISE EXCEPTION '角色 root 不是超级用户：容器实例应使用 POSTGRES_USER=root 初始化，且本脚本不负责恢复该属性，请先修正再重跑';
    END IF;
END $$;

DO $$
DECLARE
    v_db_name TEXT := 'rust_web_template';
    v_role TEXT;
BEGIN
    -- 故意不含 root：root 的权限一律不回收，避免脚本对超级用户产生任何副作用
    FOREACH v_role IN ARRAY ARRAY['admin', 'customer', 'guest']
    LOOP
        IF EXISTS (SELECT 1 FROM pg_roles WHERE rolname = v_role) THEN
            EXECUTE format('REVOKE ALL ON ALL TABLES IN SCHEMA public FROM %I', v_role);
            EXECUTE format('REVOKE ALL ON ALL SEQUENCES IN SCHEMA public FROM %I', v_role);
            EXECUTE format('REVOKE ALL ON ALL FUNCTIONS IN SCHEMA public FROM %I', v_role);
            EXECUTE format('REVOKE ALL ON SCHEMA public FROM %I', v_role);
            EXECUTE format('REVOKE ALL ON DATABASE %I FROM %I', v_db_name, v_role);
            EXECUTE format('ALTER DEFAULT PRIVILEGES IN SCHEMA public REVOKE ALL ON TABLES FROM %I', v_role);
            EXECUTE format('ALTER DEFAULT PRIVILEGES IN SCHEMA public REVOKE ALL ON SEQUENCES FROM %I', v_role);
            EXECUTE format('ALTER DEFAULT PRIVILEGES IN SCHEMA public REVOKE ALL ON FUNCTIONS FROM %I', v_role);
        END IF;
    END LOOP;
END $$;

-- --------------------------------------------------------
-- 2. 创建角色
-- --------------------------------------------------------

-- 2.1 创建 admin 角色（业务系统管理者）
-- 定位: 业务系统管理者
-- 权限: 业务全表读写、部分业务配置，无创建/删除库和角色权限
-- 使用人群: 平台后台管理员账号
DO $$
DECLARE
    v_admin_password TEXT := 'admin@example.com';  -- admin 用户密码
BEGIN
    IF NOT EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'admin') THEN
        EXECUTE format('CREATE ROLE admin WITH LOGIN NOSUPERUSER NOCREATEDB NOCREATEROLE INHERIT NOREPLICATION CONNECTION LIMIT 20 PASSWORD %L', v_admin_password);
        COMMENT ON ROLE admin IS '业务系统管理者 - 后台管理系统专用账号';
        RAISE NOTICE '角色 admin 创建成功';
    ELSE
        EXECUTE format('ALTER ROLE admin WITH PASSWORD %L', v_admin_password);
        RAISE NOTICE '角色 admin 已存在，密码已更新';
    END IF;
END $$;

-- 2.2 创建 customer 角色（入驻/普通用户）
-- 定位: 入驻/普通用户
-- 权限: 仅自身业务表增删改查，无结构修改
-- 使用人群: 平台普通用户
DO $$
DECLARE
    v_customer_password TEXT := 'customer@example.com';  -- customer 用户密码
BEGIN
    IF NOT EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'customer') THEN
        EXECUTE format('CREATE ROLE customer WITH LOGIN NOSUPERUSER NOCREATEDB NOCREATEROLE INHERIT NOREPLICATION CONNECTION LIMIT 100 PASSWORD %L', v_customer_password);
        COMMENT ON ROLE customer IS '普通用户 - 业务系统普通用户账号，带RLS';
        RAISE NOTICE '角色 customer 创建成功';
    ELSE
        EXECUTE format('ALTER ROLE customer WITH PASSWORD %L', v_customer_password);
        RAISE NOTICE '角色 customer 已存在，密码已更新';
    END IF;
END $$;

-- 2.3 创建 guest 角色（匿名/访客）
-- 定位: 匿名/访客
-- 权限: 仅公开数据只读查询
-- 使用人群: 游客、匿名查看用户
DO $$
DECLARE
    v_guest_password TEXT := 'guest@example.com';  -- guest 用户密码
BEGIN
    IF NOT EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'guest') THEN
        EXECUTE format('CREATE ROLE guest WITH LOGIN NOSUPERUSER NOCREATEDB NOCREATEROLE INHERIT NOREPLICATION CONNECTION LIMIT 50 PASSWORD %L', v_guest_password);
        COMMENT ON ROLE guest IS '匿名访客 - 访客专用账号，严格受限';
        RAISE NOTICE '角色 guest 创建成功';
    ELSE
        EXECUTE format('ALTER ROLE guest WITH PASSWORD %L', v_guest_password);
        RAISE NOTICE '角色 guest 已存在，密码已更新';
    END IF;
END $$;

-- --------------------------------------------------------
-- 3. 授予数据库连接权限
-- --------------------------------------------------------

DO $$
DECLARE
    v_db_name TEXT := 'rust_web_template';
BEGIN
    -- 授予数据库访问权限
    EXECUTE format('GRANT CONNECT ON DATABASE %I TO admin', v_db_name);
    EXECUTE format('GRANT CONNECT ON DATABASE %I TO customer', v_db_name);
    EXECUTE format('GRANT CONNECT ON DATABASE %I TO guest', v_db_name);
END $$;

-- 授予 schema 使用权限
GRANT USAGE ON SCHEMA public TO admin;
GRANT USAGE ON SCHEMA public TO customer;
GRANT USAGE ON SCHEMA public TO guest;

-- --------------------------------------------------------
-- 4. root 角色：不做任何权限变更
-- --------------------------------------------------------
-- root 是超级用户且是业务对象 owner，隐式拥有全部权限，无需也无法通过 GRANT 增强，
-- 因此这里不再输出任何 GRANT / ALTER DEFAULT PRIVILEGES：
-- 一是冗余，二是 ALTER DEFAULT PRIVILEGES 会给 root 之后创建的每张表写入显式 ACL，
-- 让权限审计与 pg_dump 产物多出噪音，反而模糊了“root 的全权来自超级用户与 owner”这一事实。
-- 唯一的例外见 4.1（对象所有权兜底）与 9.3（pgbouncer_auth 执行权限）。

-- --------------------------------------------------------
-- 4.1 将 public schema 下对象的所有权转移到 root
-- --------------------------------------------------------
-- 以超级用户 root 执行，确保 root 是业务对象 owner：
-- 迁移脚本以 root 连接执行 CREATE TABLE/ENUM，owner 默认为 root；
-- 若历史上用其他角色（如 postgres）执行过迁移，此处兜底纠正。
-- 只处理当前非 root 拥有的对象，可重复执行（幂等）。
DO $$
DECLARE
    r RECORD;
BEGIN
    -- 表
    FOR r IN
        SELECT tablename AS obj
        FROM pg_tables
        WHERE schemaname = 'public' AND tableowner <> 'root'
    LOOP
        EXECUTE format('ALTER TABLE %I.%I OWNER TO root', 'public', r.obj);
    END LOOP;

    -- 序列
    FOR r IN
        SELECT sequencename AS obj
        FROM pg_sequences
        WHERE schemaname = 'public' AND sequenceowner <> 'root'
    LOOP
        EXECUTE format('ALTER SEQUENCE %I.%I OWNER TO root', 'public', r.obj);
    END LOOP;

    -- 枚举类型（ALTER TYPE ... ADD VALUE 需要枚举 owner）
    FOR r IN
        SELECT t.typname AS obj
        FROM pg_type t
        JOIN pg_namespace n ON n.oid = t.typnamespace
        WHERE n.nspname = 'public'
          AND t.typtype = 'e'
          AND pg_get_userbyid(t.typowner) <> 'root'
    LOOP
        EXECUTE format('ALTER TYPE %I.%I OWNER TO root', 'public', r.obj);
    END LOOP;
END $$;

-- --------------------------------------------------------
-- 5. 配置 admin 角色权限（业务系统管理者）
-- --------------------------------------------------------
-- admin 拥有业务表的读写权限，但无 DDL 权限
-- 表不存在时跳过授权并提示，不报错（迁移建表后重跑本脚本即可补齐）

DO $$
DECLARE
    g RECORD;
BEGIN
    FOR g IN VALUES
        -- 5.0 系统表读写权限
        ('sys_access_key', 'SELECT, INSERT, UPDATE', 'admin'),
        ('sys_domain', 'SELECT, INSERT, UPDATE', 'admin'),
        ('sys_endpoint', 'SELECT, INSERT, UPDATE, DELETE', 'admin'),
        ('sys_login_log', 'SELECT, INSERT, UPDATE', 'admin'),
        ('sys_menu', 'SELECT, INSERT, UPDATE', 'admin'),
        ('sys_operation_log', 'SELECT, INSERT, UPDATE', 'admin'),
        ('sys_organization', 'SELECT, INSERT, UPDATE', 'admin'),
        ('sys_role', 'SELECT, INSERT, UPDATE', 'admin'),
        ('sys_role_menu', 'SELECT, INSERT, UPDATE', 'admin'),
        ('sys_tokens', 'SELECT, INSERT, UPDATE', 'admin'),
        ('sys_user', 'SELECT, INSERT, UPDATE', 'admin'),
        ('sys_user_role', 'SELECT, INSERT, UPDATE', 'admin'),
        -- 5.1-5.3 通用业务表
        ('tb_user', 'SELECT, INSERT, UPDATE', 'admin'),
        ('tb_system_config', 'SELECT, INSERT, UPDATE', 'admin'),
        ('tb_scheduled_task_record', 'SELECT, INSERT', 'admin')
    LOOP
        IF to_regclass(format('public.%I', g.column1)) IS NOT NULL THEN
            EXECUTE format('GRANT %s ON %I.%I TO %I', g.column2, 'public', g.column1, g.column3);
        ELSE
            RAISE NOTICE '表 % 不存在，跳过授权（迁移后重跑本脚本可补齐）', g.column1;
        END IF;
    END LOOP;
END $$;

-- 5.5 序列权限
GRANT USAGE ON ALL SEQUENCES IN SCHEMA public TO admin;

-- 5.6 未来对象的默认权限
ALTER DEFAULT PRIVILEGES IN SCHEMA public GRANT SELECT ON TABLES TO admin;

-- --------------------------------------------------------
-- 6. 配置 customer 角色权限（普通用户）
-- --------------------------------------------------------
-- customer 仅可操作自身数据，通过 RLS 限制
-- 表不存在时跳过授权并提示，不报错（迁移建表后重跑本脚本即可补齐）

DO $$
DECLARE
    g RECORD;
BEGIN
    FOR g IN VALUES
        -- 6.1-6.2 业务表（RLS 限制）
        ('tb_user', 'SELECT, INSERT, UPDATE', 'customer'),
        ('tb_system_config', 'SELECT', 'customer')
    LOOP
        IF to_regclass(format('public.%I', g.column1)) IS NOT NULL THEN
            EXECUTE format('GRANT %s ON %I.%I TO %I', g.column2, 'public', g.column1, g.column3);
        ELSE
            RAISE NOTICE '表 % 不存在，跳过授权（迁移后重跑本脚本可补齐）', g.column1;
        END IF;
    END LOOP;
END $$;

-- 6.4 序列权限
GRANT USAGE ON ALL SEQUENCES IN SCHEMA public TO customer;

-- --------------------------------------------------------
-- 7. 配置 guest 角色权限（匿名访客）
-- --------------------------------------------------------
-- guest 仅可访问公开数据
-- 表不存在时跳过授权并提示，不报错（迁移建表后重跑本脚本即可补齐）

DO $$
DECLARE
    g RECORD;
BEGIN
    FOR g IN VALUES
        -- 7.1 公开表
        ('tb_system_config', 'SELECT', 'guest')
    LOOP
        IF to_regclass(format('public.%I', g.column1)) IS NOT NULL THEN
            EXECUTE format('GRANT %s ON %I.%I TO %I', g.column2, 'public', g.column1, g.column3);
        ELSE
            RAISE NOTICE '表 % 不存在，跳过授权（迁移后重跑本脚本可补齐）', g.column1;
        END IF;
    END LOOP;
END $$;

-- 7.2 序列权限
GRANT USAGE ON ALL SEQUENCES IN SCHEMA public TO guest;

-- --------------------------------------------------------
-- 8. 行级安全策略 (RLS) 配置
-- --------------------------------------------------------
-- 为 customer 角色启用行级安全，确保只能访问自己的数据

-- 8.1 为 tb_user 表启用 RLS
ALTER TABLE tb_user ENABLE ROW LEVEL SECURITY;
ALTER TABLE tb_user NO FORCE ROW LEVEL SECURITY;

-- ------------------------------------------------------------------------------
-- 策略1：【登录专用】允许未登录时查询用户和创建用户
-- 作用：登录、找回密码、手机号验证 专用
-- ------------------------------------------------------------------------------
DROP POLICY IF EXISTS user_login_access ON tb_user;
CREATE POLICY user_login_access ON tb_user
    FOR SELECT
    TO customer
    USING (true);

DROP POLICY IF EXISTS user_register_access ON tb_user;
CREATE POLICY user_register_access ON tb_user
    FOR INSERT
    TO customer
    WITH CHECK (true);

-- ------------------------------------------------------------------------------
-- 策略2：【登录后】用户只能查看/操作自己的数据
-- 作用：登录成功后，只能访问自己的完整信息
-- ------------------------------------------------------------------------------
DROP POLICY IF EXISTS user_self_access ON tb_user; -- 删除旧策略
DROP POLICY IF EXISTS user_self_update ON tb_user;
CREATE POLICY user_self_update ON tb_user
    FOR UPDATE
    TO customer
    USING (id = NULLIF(current_setting('app.current_user_id', true), '')::INTEGER);

-- admin 可以查看所有用户
DROP POLICY IF EXISTS user_admin_access ON tb_user;
CREATE POLICY user_admin_access ON tb_user
    FOR ALL
    TO admin
    USING (true)
    WITH CHECK (true);

-- 8.2 为 tb_scheduled_task_record 表启用 RLS
ALTER TABLE tb_scheduled_task_record ENABLE ROW LEVEL SECURITY;
ALTER TABLE tb_scheduled_task_record NO FORCE ROW LEVEL SECURITY;

DROP POLICY IF EXISTS scheduled_task_record_admin_select ON tb_scheduled_task_record;
DROP POLICY IF EXISTS scheduled_task_record_admin_insert ON tb_scheduled_task_record;

CREATE POLICY scheduled_task_record_admin_select ON tb_scheduled_task_record
    FOR SELECT
    TO admin
    USING (true);

CREATE POLICY scheduled_task_record_admin_insert ON tb_scheduled_task_record
    FOR INSERT
    TO admin
    WITH CHECK (true);

-- 9. 创建辅助函数
-- --------------------------------------------------------

-- 9.1 设置当前用户 ID 的函数（用于 RLS）
CREATE OR REPLACE FUNCTION set_app_user_id(user_id INTEGER)
RETURNS VOID AS $$
BEGIN
    PERFORM set_config('app.current_user_id', user_id::TEXT, false);
END;
$$ LANGUAGE plpgsql SECURITY DEFINER;

-- 授予函数执行权限
GRANT EXECUTE ON FUNCTION set_app_user_id(INTEGER) TO customer;
GRANT EXECUTE ON FUNCTION set_app_user_id(INTEGER) TO admin;

-- 9.2 清除当前用户 ID 的函数
CREATE OR REPLACE FUNCTION clear_app_user_id()
RETURNS VOID AS $$
BEGIN
    PERFORM set_config('app.current_user_id', '', false);
END;
$$ LANGUAGE plpgsql SECURITY DEFINER;

GRANT EXECUTE ON FUNCTION clear_app_user_id() TO customer;
GRANT EXECUTE ON FUNCTION clear_app_user_id() TO admin;
GRANT EXECUTE ON FUNCTION clear_app_user_id() TO guest;

-- 9.3 PgBouncer 认证查询函数（auth_query）
-- PgBouncer 以 root 身份调用本函数获取任意角色的 SCRAM 校验串，
-- 使 admin/customer/guest（不在 pgbouncer 的 userlist.txt 中）也能登录连接池；
-- SECURITY DEFINER 保证 root 即使不是超级用户也能读取 pg_shadow（容器默认 root 就是超级用户，这里只作兜底）。
CREATE OR REPLACE FUNCTION pgbouncer_auth(p_user TEXT)
RETURNS TABLE(usename NAME, passwd TEXT)
LANGUAGE sql
SECURITY DEFINER
SET search_path = pg_catalog
AS $$
    SELECT u.usename, u.passwd FROM pg_shadow u WHERE u.usename = p_user;
$$;

REVOKE ALL ON FUNCTION pgbouncer_auth(TEXT) FROM PUBLIC;
GRANT EXECUTE ON FUNCTION pgbouncer_auth(TEXT) TO root;

-- --------------------------------------------------------
-- 10. 验证脚本
-- --------------------------------------------------------
-- 查询角色和权限信息

-- 查看所有角色
SELECT
    rolname AS "角色名",
    rolcreatedb AS "可创建数据库",
    rolcreaterole AS "可创建角色",
    rolsuper AS "超级用户",
    rolconnlimit AS "连接限制",
    obj_description(oid, 'pg_authid') AS "角色说明"
FROM pg_roles
WHERE rolname IN ('root', 'admin', 'customer', 'guest')
ORDER BY rolname;

-- 查看表权限
SELECT
    grantee AS "角色",
    table_name AS "表名",
    string_agg(privilege_type, ', ' ORDER BY privilege_type) AS "权限"
FROM information_schema.table_privileges
WHERE grantee IN ('root', 'admin', 'customer', 'guest')
    AND table_schema = 'public'
GROUP BY grantee, table_name
ORDER BY grantee, table_name;

-- 查看 RLS 策略
SELECT
    schemaname,
    tablename,
    policyname,
    permissive,
    roles,
    cmd,
    qual,
    with_check
FROM pg_policies
WHERE schemaname = 'public'
ORDER BY tablename, policyname;
