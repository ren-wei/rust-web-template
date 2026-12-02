import { requestGet, PageRequest, axiosInstance } from "../base";

/**
 * 获取操作日志分页列表
 * @param params 分页查询参数
 * @returns 分页操作日志列表
 */
export function getPaginatedOperationLogs(params: OperationLogPageRequest): Promise<PaginatedData<SysOperationLogModel>> {
    return requestGet("/admin/operation-log", params);
}

/**
 * 按当前筛选条件导出操作日志 CSV
 * @param params 导出筛选参数
 * @returns CSV 文件内容
 */
export function exportOperationLogs(params: OperationLogExportRequest): Promise<Blob> {
    return axiosInstance.get("/admin/operation-log/export", {
        params,
        responseType: "blob",
    }) as unknown as Promise<Blob>;
}

/**
 * 操作日志筛选条件
 */
export interface OperationLogFilter {
    /** 关键词：操作人 / 域 / IP / User-Agent / 模块 / 描述 / URL */
    keywords?: string;
    /** 开始时间，格式 YYYY-MM-DD HH:mm:ss */
    startTime?: string;
    /** 结束时间，格式 YYYY-MM-DD HH:mm:ss */
    endTime?: string;
    /** 操作人 */
    username?: string;
    /** 请求方法：POST / PUT / PATCH / DELETE */
    method?: string;
}

/**
 * 操作日志分页查询请求
 */
export interface OperationLogPageRequest extends PageRequest, OperationLogFilter {}

/**
 * 操作日志导出请求
 */
export interface OperationLogExportRequest extends OperationLogFilter {
    /** 最大导出行数，默认 10000 */
    limit?: number;
}

/**
 * 操作日志模型
 */
export interface SysOperationLogModel {
    /** 日志ID */
    id: string;
    /** 用户ID */
    userId: string;
    /** 用户名 */
    username: string;
    /** 域名 */
    domain: string;
    /** 模块名称 */
    moduleName: string;
    /** 描述 */
    description: string;
    /** 请求ID */
    requestId: string;
    /** HTTP方法 */
    method: string;
    /** URL */
    url: string;
    /** IP地址 */
    ip: string;
    /** 用户代理 */
    userAgent?: string;
    /** 请求参数 */
    params?: Record<string, any>;
    /** 请求体 */
    body?: Record<string, any>;
    /** 响应 */
    response?: Record<string, any>;
    /** 开始时间 */
    startTime: number;
    /** 结束时间 */
    endTime: number;
    /** 耗时（毫秒） */
    duration: number;
    /** 创建时间 */
    createdAt: number;
}

/**
 * 分页数据包装
 */
export interface PaginatedData<T> {
    /** 当前页码 */
    current: number;
    /** 每页大小 */
    size: number;
    /** 总记录数 */
    total: number;
    /** 数据列表 */
    records: T[];
}
