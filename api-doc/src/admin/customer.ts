// 本文件由 scripts/generate.ts 从 openapi.json 自动生成，请勿手改

import { requestGet, requestPut } from "../base";

export interface ListCustomersParams {
    /** 当前页码，默认 1 */
    current?: number | null;
    /** 每页大小，默认 10 */
    size?: number | null;
    /** 搜索关键词（用户名/邮箱/手机号） */
    keywords?: string | null;
    /** 状态筛选 */
    status?: Status | null;
}

/**
 * 用户分页列表
 */
export function listCustomers(params: ListCustomersParams): Promise<CustomerUserPageResponse | null> {
    return requestGet(`/admin/customer`, params);
}

/**
 * 用户详情
 */
export function getCustomer(id: number): Promise<CustomerUserResponse | null> {
    return requestGet(`/admin/customer/${encodeURIComponent(id)}`);
}

/**
 * 启用/禁用用户
 */
export function updateCustomerStatus(id: number, body: UpdateCustomerStatusRequest): Promise<CustomerUserResponse | null> {
    return requestPut(`/admin/customer/${encodeURIComponent(id)}/status`, body);
}

export enum Status {
    Enabled = "enabled",
    Disabled = "disabled",
    Banned = "banned",
}

/** 用户信息响应 */
export interface CustomerUserResponse {
    avatar?: string | null;
    /** 创建时间（时间戳，毫秒） */
    createdAt: number;
    email?: string | null;
    id: number;
    /** 最近在线：5 分钟内发过请求 */
    isOnline: boolean;
    /** 最近登录（时间戳，毫秒） */
    lastLoginAt?: number | null;
    phoneNumber?: string | null;
    status: Status;
    username: string;
}

/** 用户分页响应 */
export interface CustomerUserPageResponse {
    current: number;
    records: CustomerUserResponse[];
    size: number;
    total: number;
}

/** 更新用户状态请求 */
export interface UpdateCustomerStatusRequest {
    /** 目标状态（仅支持 enabled / banned） */
    status: Status;
}
