import { requestGet, PageRequest, axiosInstance } from "../base";

/**
 * 获取登录日志分页列表
 * @param params 分页查询参数
 * @returns 分页登录日志列表
 */
export function getPaginatedLoginLogs(params: LoginLogPageRequest): Promise<PaginatedData<SysLoginLogModel>> {
    return requestGet("/admin/login-log", params);
}

/**
 * 按当前筛选条件导出登录日志 CSV
 * @param params 导出筛选参数
 * @returns CSV 文件内容
 */
export function exportLoginLogs(params: LoginLogExportRequest): Promise<Blob> {
    return axiosInstance.get("/admin/login-log/export", {
        params,
        responseType: "blob",
    }) as unknown as Promise<Blob>;
}

/**
 * 登录日志筛选条件
 */
export interface LoginLogFilter {
    /** 关键词：账号 / 域 / IP / 地址 / User-Agent */
    keywords?: string;
    /** 开始时间，格式 YYYY-MM-DD HH:mm:ss */
    startTime?: string;
    /** 结束时间，格式 YYYY-MM-DD HH:mm:ss */
    endTime?: string;
    /** 登录结果：success / failed */
    result?: string;
    /** 登录类型 */
    loginType?: string;
}

/**
 * 登录日志分页查询请求
 */
export interface LoginLogPageRequest extends PageRequest, LoginLogFilter {}

/**
 * 登录日志导出请求
 */
export interface LoginLogExportRequest extends LoginLogFilter {
    /** 最大导出行数，默认 10000 */
    limit?: number;
}

/**
 * 登录日志模型
 */
export interface SysLoginLogModel {
    /** 日志ID */
    id: string;
    /** 用户ID */
    userId: string;
    /** 用户名 */
    username: string;
    /** 域名 */
    domain: string;
    /** 登录时间 */
    loginTime: number;
    /** IP地址 */
    ip: string;
    /** 端口 */
    port?: number;
    /** 地址 */
    address: string;
    /** 用户代理 */
    userAgent: string;
    /** 请求ID */
    requestId: string;
    /** 类型 */
    type: string;
    /** 创建时间 */
    createdAt: number;
    /** 创建人 */
    createdBy: string;
    /** 登录结果：success / failed */
    result: string;
    /** 失败原因（仅失败时存在） */
    failReason?: string;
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
