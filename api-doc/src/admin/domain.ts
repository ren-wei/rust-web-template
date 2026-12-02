// 本文件由 scripts/generate.ts 从 openapi.json 自动生成，请勿手改

import { requestDelete, requestGet, requestPost, requestPut } from "../base";

export interface GetPaginatedDomainsParams {
    /** 当前页码，默认 1 */
    current?: number | null;
    /** 每页大小，默认 10 */
    size?: number | null;
    /** 搜索关键词（域名称） */
    keywords?: string | null;
}

/**
 * 获取域名列表
 */
export function getPaginatedDomains(params: GetPaginatedDomainsParams): Promise<SysDomainPageResponse | null> {
    return requestGet(`/admin/domain`, params);
}

/**
 * 更新域名
 */
export function updateDomain(body: UpdateDomainRequest): Promise<SysDomainResponse | null> {
    return requestPut(`/admin/domain`, body);
}

/**
 * 创建域名
 */
export function createDomain(body: CreateDomainRequest): Promise<SysDomainResponse | null> {
    return requestPost(`/admin/domain`, body);
}

/**
 * 获取域名详情
 */
export function getDomain(id: string): Promise<SysDomainResponse | null> {
    return requestGet(`/admin/domain/${encodeURIComponent(id)}`);
}

/**
 * 删除域名
 */
export function deleteDomain(id: string): Promise<void> {
    return requestDelete(`/admin/domain/${encodeURIComponent(id)}`);
}

export enum Status {
    Enabled = "enabled",
    Disabled = "disabled",
    Banned = "banned",
}

/** 域响应 */
export interface SysDomainResponse {
    /** 域编码 */
    code: string;
    /** 创建时间（毫秒时间戳） */
    created_at: number;
    /** 创建人用户ID */
    created_by: string;
    /** 创建人显示名称；`created_by` 存的是用户 ID，未登记（如系统写入）时为空 */
    created_by_name?: string | null;
    /** 描述 */
    description?: string | null;
    /** 域ID */
    id: number;
    /** 域名称 */
    name: string;
    /** 状态 */
    status: Status;
    /** 更新时间（毫秒时间戳） */
    updated_at?: number | null;
    /** 更新人用户ID */
    updated_by?: string | null;
}

/** 域分页响应 */
export interface SysDomainPageResponse {
    current: number;
    records: SysDomainResponse[];
    size: number;
    total: number;
}

/** 更新域 */
export interface UpdateDomainRequest {
    /** 域编码 */
    code: string;
    /** 描述 */
    description?: string | null;
    /** 域名称 */
    name: string;
    /** 域ID */
    id: string;
}

/** 创建域 */
export interface CreateDomainRequest {
    /** 域编码 */
    code: string;
    /** 描述 */
    description?: string | null;
    /** 域名称 */
    name: string;
}
