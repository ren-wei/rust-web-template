-- ========================================================
-- Rust Web 应用模板数据库设计（业务表部分）
-- ========================================================
-- 这份文件是**设计参考文档**，与真正的建表语句（`migration/src/schemas/`）保持一致：
-- 加表 / 改列时同步改这里（`sys_` 前缀的系统表不需要同步，见
-- `docs/src/development/engineering/workflow.md`）。
-- 角色授权与行级安全见同目录的 `roles.sql`。

-- --------------------------------------------------------
-- 1. 枚举类型定义 (PostgreSQL)
-- --------------------------------------------------------

-- 状态枚举: enabled(启用), disabled(禁用), banned(封禁)
CREATE TYPE status AS ENUM ('enabled', 'disabled', 'banned');

-- 用户来源枚举
CREATE TYPE user_source AS ENUM (
    'self_registered',  -- 自助注册（值不用 self: 它是 Rust 关键字，sea-orm-codegen 无法生成合法变体名）
    'admin'             -- 后台代客创建
);

-- 2. 用户表 (tb_user)
-- --------------------------------------------------------
-- 说明: 平台账号（前台注册用户），登录凭据为邮箱或手机号
-- --------------------------------------------------------
CREATE TABLE tb_user (
    id                  SERIAL PRIMARY KEY,
    open_id             VARCHAR(50),                    -- 微信/第三方平台唯一标识
    username            VARCHAR(50) NOT NULL,           -- 用户名显示名（可重复，不用于登录）
    password            VARCHAR(100) NOT NULL,          -- 加密密码
    avatar              VARCHAR(255),                   -- 头像URL
    email               VARCHAR(255) UNIQUE,            -- 邮箱
    phone_number        VARCHAR(20) UNIQUE,             -- 手机号
    status              status NOT NULL DEFAULT 'enabled',
    created_at          TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at          TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    last_login_at       TIMESTAMP,                      -- 最后登录时间
    source              user_source NOT NULL DEFAULT 'self_registered', -- 来源: self_registered(自助注册), admin(后台代客创建)
    deletion_requested_at  TIMESTAMP,                   -- 注销申请时间
    deletion_effective_at  TIMESTAMP,                   -- 冻结期结束 / 预定删除时间
    deletion_cancelled_at  TIMESTAMP,                   -- 最近一次撤销注销时间
    deletion_completed_at  TIMESTAMP,                   -- 业务数据删除与 PII 匿名化完成时间
    deletion_reason        VARCHAR(255)                  -- 用户填写的注销原因
);

COMMENT ON TABLE tb_user IS '用户表';
CREATE INDEX idx_tb_user_deletion_due
    ON tb_user(deletion_effective_at)
    WHERE deletion_effective_at IS NOT NULL
      AND deletion_completed_at IS NULL;

-- 13. 系统配置表 (tb_system_config)
-- --------------------------------------------------------
-- 说明: 系统级配置参数
-- --------------------------------------------------------
CREATE TABLE tb_system_config (
    id              SERIAL PRIMARY KEY,
    config_key      VARCHAR(100) NOT NULL UNIQUE,   -- 配置键
    config_value    TEXT NOT NULL,                  -- 配置值
    description     VARCHAR(255),                   -- 配置说明
    is_active       BOOLEAN NOT NULL DEFAULT TRUE,
    created_at      TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at      TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP
);

COMMENT ON TABLE tb_system_config IS '系统配置表';

-- 配置项由 server/service 的 CONFIG_SPECS 定义并随迁移落库；新模块在这里追加自己的键

-- 16. 定时任务执行记录表 (tb_scheduled_task_record)
-- --------------------------------------------------------
-- 说明: 记录服务内置定时任务每次实际执行的结果
-- --------------------------------------------------------
CREATE TABLE tb_scheduled_task_record (
    id              SERIAL PRIMARY KEY,
    task_name       VARCHAR(100) NOT NULL,
    started_at      TIMESTAMP NOT NULL,
    completed_at    TIMESTAMP NOT NULL,
    duration_ms     BIGINT NOT NULL,
    status          VARCHAR(20) NOT NULL,           -- success / failed
    error_message   VARCHAR(1000),
    created_at      TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    metrics         JSONB                           -- 本轮统计指标（各任务自报计数，JSON 对象）
);

COMMENT ON TABLE tb_scheduled_task_record IS '定时任务执行记录表';
COMMENT ON COLUMN tb_scheduled_task_record.task_name IS '定时任务名称';
COMMENT ON COLUMN tb_scheduled_task_record.duration_ms IS '执行耗时（毫秒）';
COMMENT ON COLUMN tb_scheduled_task_record.status IS '执行结果: success / failed';
COMMENT ON COLUMN tb_scheduled_task_record.error_message IS '失败原因';
COMMENT ON COLUMN tb_scheduled_task_record.metrics IS '本轮统计指标（JSON 对象，键因任务而异）';

CREATE INDEX idx_tb_scheduled_task_record_started_at
    ON tb_scheduled_task_record(started_at);
CREATE INDEX idx_tb_scheduled_task_record_task_name_started_at
    ON tb_scheduled_task_record(task_name, started_at);
CREATE INDEX idx_tb_scheduled_task_record_status
    ON tb_scheduled_task_record(status);

