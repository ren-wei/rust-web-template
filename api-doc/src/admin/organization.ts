import { requestGet, PageRequest } from "../base";

/**
 * 获取组织分页列表
 * @param params 分页查询参数
 * @returns 分页组织列表
 */
export function getPaginatedOrganizations(params: OrganizationPageRequest): Promise<PaginatedData<SysOrganizationModel>> {
    return requestGet("/admin/organization", params);
}

/**
 * 组织分页查询请求
 */
export interface OrganizationPageRequest extends PageRequest {
    /** 搜索关键词 */
    keywords?: string;
}

/**
 * 组织模型
 */
export interface SysOrganizationModel {
    /** 组织ID */
    id: string;
    /** 组织编码 */
    code: string;
    /** 组织名称 */
    name: string;
    /** 描述 */
    description?: string;
    /** 父组织ID */
    pid: string;
    /** 状态 */
    status: Status;
    /** 创建时间 */
    created_at: number;
    /** 创建人 */
    created_by: string;
    /** 更新时间 */
    updated_at?: number;
    /** 更新人 */
    updated_by?: string;
}

/**
 * 状态枚举
 */
export enum Status {
    /** 已禁用 */
    Banned = "banned",
    /** 已停用 */
    Disabled = "disabled",
    /** 已启用 */
    Enabled = "enabled",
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
