import { requestGet } from "../base";

/**
 * 查询服务器 systemd journal 日志（只读）
 * @param params 查询条件
 * @returns 日志列表与增量游标
 */
export function listSystemLogs(params: SystemLogQuery): Promise<SystemLogPage> {
    return requestGet("/admin/system-log", params);
}

/**
 * 系统日志查询条件
 */
export interface SystemLogQuery {
    /** systemd 单元名，必须在白名单内；缺省用白名单第一个 */
    unit?: string;
    /** 最低级别 0..=7（0=EMERG，3=ERROR，4=WARNING，6=INFO，7=DEBUG），缺省 4 */
    priority?: number;
    /** 关键词（按正则匹配），最长 128 字符 */
    keyword?: string;
    /** 起始时间：-15m / -2h / -1d / today / 2026-10-07 09:00:00 */
    since?: string;
    /** 结束时间，格式同 since */
    until?: string;
    /** 返回行数，缺省 200，最大 1000 */
    lines?: number;
    /** 增量游标：传入时只返回该游标之后的日志 */
    cursor?: string;
}

/**
 * 系统日志行
 */
export interface SystemLogEntry {
    /** journal 游标 */
    cursor: string;
    /** 记录时间（毫秒时间戳） */
    timestamp: number;
    /** 优先级 0..=7 */
    priority: number;
    /** 级别名 */
    level: string;
    /** 产生日志的 systemd 单元 */
    unit: string;
    /** 进程号 */
    pid?: number;
    /** 日志正文（已脱敏、超长截断；保留 ANSI 颜色转义，由前端解析渲染） */
    message: string;
    /** 正文是否被截断 */
    truncated: boolean;
}

/**
 * 系统日志查询结果
 */
export interface SystemLogPage {
    /** 日志列表（按时间正序） */
    entries: SystemLogEntry[];
    /** 最后一条的游标，供下一次增量拉取 */
    cursor?: string;
    /** 是否触达行数上限（可能还有更多） */
    hasMore: boolean;
    /** 可查看的单元白名单 */
    availableUnits: string[];
    /** 本次实际查询的单元 */
    unit: string;
}
