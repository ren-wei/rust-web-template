// 本文件由 scripts/generate.ts 从 openapi.json 自动生成，请勿手改

import { requestDelete, requestGet, requestPost, requestPut } from "../base";

export interface GetPaginatedRolesParams {
    /** 当前页码，默认 1 */
    current?: number | null;
    /** 每页大小，默认 10 */
    size?: number | null;
    /** 搜索关键词（角色名称） */
    keywords?: string | null;
}

/**
 * 获取角色列表
 */
export function getPaginatedRoles(params: GetPaginatedRolesParams): Promise<RolePageResponse | null> {
    return requestGet(`/admin/role`, params);
}

/**
 * 更新角色
 */
export function updateRole(body: UpdateRoleRequest): Promise<RoleResponse | null> {
    return requestPut(`/admin/role`, body);
}

/**
 * 创建角色
 */
export function createRole(body: CreateRoleRequest): Promise<RoleResponse | null> {
    return requestPost(`/admin/role`, body);
}

/**
 * 获取角色详情
 */
export function getRole(id: string): Promise<RoleResponse | null> {
    return requestGet(`/admin/role/${encodeURIComponent(id)}`);
}

/**
 * 删除角色
 */
export function deleteRole(id: string): Promise<void> {
    return requestDelete(`/admin/role/${encodeURIComponent(id)}`);
}

export enum Status {
    Enabled = "enabled",
    Disabled = "disabled",
    Banned = "banned",
}

/** 角色响应 */
export interface RoleResponse {
    /** 角色编码 */
    code: string;
    /** 创建时间（毫秒时间戳） */
    created_at: number;
    /** 创建人用户ID */
    created_by: string;
    /** 创建人显示名称；`created_by` 存的是用户 ID，未登记（如系统写入）时为空 */
    created_by_name?: string | null;
    /** 描述 */
    description?: string | null;
    /** 角色ID */
    id: number;
    /** 角色名称 */
    name: string;
    /** 父角色ID */
    pid: string;
    /** 状态 */
    status: Status;
    /** 更新时间（毫秒时间戳） */
    updated_at?: number | null;
    /** 更新人用户ID */
    updated_by?: string | null;
}

/** 角色分页响应 */
export interface RolePageResponse {
    current: number;
    records: RoleResponse[];
    size: number;
    total: number;
}

/** 更新角色 */
export interface UpdateRoleRequest {
    /** 角色编码 */
    code: string;
    /** 描述 */
    description?: string | null;
    /** 角色名称 */
    name: string;
    /** 父角色ID */
    pid: string;
    /** 状态 */
    status: Status;
    /** 角色ID */
    id: string;
}

/** 创建角色 */
export interface CreateRoleRequest {
    /** 角色编码 */
    code: string;
    /** 描述 */
    description?: string | null;
    /** 角色名称 */
    name: string;
    /** 父角色ID */
    pid: string;
    /** 状态 */
    status: Status;
}
