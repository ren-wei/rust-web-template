// 本文件由 scripts/generate.ts 从 openapi.json 自动生成，请勿手改

import { requestGet } from "../base";

export interface ListScheduledTaskRecordsParams {
    /** 当前页码，默认 1。 */
    current?: number | null;
    /** 每页大小，默认 10。 */
    size?: number | null;
    /** 任务名称，支持模糊匹配。 */
    taskName?: string | null;
    /** 执行结果：success / failed。 */
    status?: string | null;
}

/**
 * 定时任务执行记录分页列表
 */
export function listScheduledTaskRecords(params: ListScheduledTaskRecordsParams): Promise<AdminScheduledTaskRecordPageResponse | null> {
    return requestGet(`/admin/scheduled-task/records`, params);
}

/** 定时任务执行记录响应。 */
export interface AdminScheduledTaskRecordResponse {
    /** 执行结束时间（时间戳，毫秒）。 */
    completedAt: number;
    /** 记录创建时间（时间戳，毫秒）。 */
    createdAt: number;
    /** 执行耗时（毫秒）。 */
    durationMs: number;
    errorMessage?: string | null;
    id: number;
    /** 本轮统计指标（JSON 对象，键因任务而异）。 */
    metrics?: unknown;
    /** 执行开始时间（时间戳，毫秒）。 */
    startedAt: number;
    /** 执行结果：success / failed。 */
    status: string;
    taskName: string;
}

/** 定时任务执行记录分页响应。 */
export interface AdminScheduledTaskRecordPageResponse {
    current: number;
    records: AdminScheduledTaskRecordResponse[];
    size: number;
    total: number;
}
