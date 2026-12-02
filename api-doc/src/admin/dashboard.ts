// 本文件由 scripts/generate.ts 从 openapi.json 自动生成，请勿手改

import { requestGet } from "../base";

export interface GetDashboardStatsParams {
    /** 趋势天数，支持 7 到 30 天，默认 14 天。 */
    days?: number | null;
    /** 是否跳过 60 秒 Redis 缓存并强制回源数据库。 */
    refresh?: boolean | null;
}

/**
 * 获取系统实时健康状态
 */
export function getDashboardRealtime(): Promise<DashboardRealtimeResponse | null> {
    return requestGet(`/admin/dashboard/realtime`);
}

/**
 * 获取系统概览统计
 */
export function getDashboardStats(params: GetDashboardStatsParams): Promise<DashboardStatsResponse | null> {
    return requestGet(`/admin/dashboard/stats`, params);
}

export enum DashboardHealthStatus {
    Healthy = "healthy",
    Unhealthy = "unhealthy",
    Unknown = "unknown",
}

export enum DashboardHealthServiceType {
    Database = "database",
    Redis = "redis",
    ObjectStorage = "object_storage",
    Scheduler = "scheduler",
}

/** 单个依赖服务的健康状态 */
export interface DashboardHealthResponse {
    /** 失败原因 */
    error?: string | null;
    /** 响应延迟（毫秒） */
    latencyMs?: number | null;
    /** 健康状态 */
    status: DashboardHealthStatus;
    /** 服务类型 */
    type: DashboardHealthServiceType;
}

export enum DashboardRealtimeStatus {
    Healthy = "healthy",
    Degraded = "degraded",
}

/** 系统实时状态响应 */
export interface DashboardRealtimeResponse {
    /** 检查时刻（毫秒时间戳） */
    checkedAt: number;
    /** 各依赖服务健康状态 */
    services: DashboardHealthResponse[];
    /** 整体状态 */
    status: DashboardRealtimeStatus;
}

/** 累计 / 本月指标 */
export interface DashboardCumulativeKpiResponse {
    /** 后台账号数 */
    adminUserCount: number;
    /** 历史累计登录次数 */
    totalLogins: number;
    /** 历史累计注册用户数（含已注销） */
    userCount: number;
    /** 本月新增注册用户数 */
    userCreatedThisMonth: number;
}

/** 当前 / 今日指标 */
export interface DashboardCurrentKpiResponse {
    /** 今日登录次数 */
    loginsToday: number;
    /** 今日定时任务失败次数 */
    taskFailuresToday: number;
    /** 当前未注销的注册用户数 */
    userCount: number;
    /** 今日新增注册用户数 */
    userCreatedToday: number;
}

/** 关键指标 */
export interface DashboardKpiResponse {
    /** 累计 / 本月指标 */
    cumulative: DashboardCumulativeKpiResponse;
    /** 当前 / 今日指标 */
    current: DashboardCurrentKpiResponse;
}

/** 趋势数据点 */
export interface DashboardTrendResponse {
    /** 日期，格式为 YYYY-MM-DD（+08:00 业务日期）。 */
    date: string;
    /** 当日登录次数 */
    logins: number;
    /** 截至当日累计用户数 */
    userCount: number;
    /** 当日新增注册用户数 */
    usersCreated: number;
}

/** 概览统计响应 */
export interface DashboardStatsResponse {
    /** 是否直接返回 Redis 缓存 */
    fromCache: boolean;
    /** 生成时刻（毫秒时间戳） */
    generatedAt: number;
    /** 关键指标 */
    kpis: DashboardKpiResponse;
    /** 统计天数 */
    rangeDays: number;
    /** 用户 / 登录趋势 */
    trend: DashboardTrendResponse[];
}
