// 本文件由 scripts/generate.ts 从 openapi.json 自动生成，请勿手改

import { requestDelete, requestGet, requestPost } from "../base";

export interface GetPaginatedAccessKeysParams {
    /** 当前页码，默认 1 */
    current?: number | null;
    /** 每页大小，默认 10 */
    size?: number | null;
    /** 搜索关键词 */
    keywords?: string | null;
}

/**
 * 获取访问密钥列表
 */
export function getPaginatedAccessKeys(params: GetPaginatedAccessKeysParams): Promise<SysAccessKeyPageResponse | null> {
    return requestGet(`/admin/access-key`, params);
}

/**
 * 创建访问密钥
 */
export function createAccessKey(body: CreateAccessKeyRequest): Promise<SysAccessKeyResponse | null> {
    return requestPost(`/admin/access-key`, body);
}

/**
 * 删除访问密钥
 */
export function deleteAccessKey(id: string): Promise<void> {
    return requestDelete(`/admin/access-key/${encodeURIComponent(id)}`);
}

export enum Status {
    Enabled = "enabled",
    Disabled = "disabled",
    Banned = "banned",
}

/** 访问密钥响应 */
export interface SysAccessKeyResponse {
    /** 访问密钥 Key */
    access_key_id: string;
    /** 访问密钥 Secret */
    access_key_secret: string;
    /** 创建时间（毫秒时间戳） */
    created_at: number;
    /** 创建人用户ID */
    created_by: string;
    /** 创建人显示名称；`created_by` 存的是用户 ID，未登记（如系统写入）时为空 */
    created_by_name?: string | null;
    /** 描述 */
    description?: string | null;
    /** 所属域 */
    domain: string;
    /** 访问密钥ID */
    id: number;
    /** 状态 */
    status: Status;
}

/** 访问密钥分页响应 */
export interface SysAccessKeyPageResponse {
    current: number;
    records: SysAccessKeyResponse[];
    size: number;
    total: number;
}

/** 创建访问密钥 */
export interface CreateAccessKeyRequest {
    /** 描述 */
    description?: string | null;
    /** 所属域 */
    domain: string;
    /** 状态 */
    status: Status;
}
