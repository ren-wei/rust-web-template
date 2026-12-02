// 本文件由 scripts/generate.ts 从 openapi.json 自动生成，请勿手改

import { requestDelete, requestGet, requestPost, requestPut } from "../base";

export interface GetPaginatedUsersParams {
    /** 当前页码，默认 1 */
    current?: number | null;
    /** 每页大小，默认 10 */
    size?: number | null;
    /** 搜索关键词（用户名） */
    keywords?: string | null;
}

/**
 * 获取用户列表
 */
export function getPaginatedUsers(params: GetPaginatedUsersParams): Promise<UserPageResponse | null> {
    return requestGet(`/admin/user`, params);
}

/**
 * 更新用户
 */
export function updateUser(body: UpdateUserRequest): Promise<SysUserResponse | null> {
    return requestPut(`/admin/user`, body);
}

/**
 * 创建用户
 */
export function createUser(body: CreateUserRequest): Promise<SysUserResponse | null> {
    return requestPost(`/admin/user`, body);
}

/**
 * 获取所有用户
 */
export function getAllUsers(): Promise<SysUserResponse[] | null> {
    return requestGet(`/admin/user/users`);
}

/**
 * 获取用户详情
 */
export function getUser(id: string): Promise<SysUserResponse | null> {
    return requestGet(`/admin/user/${encodeURIComponent(id)}`);
}

/**
 * 删除用户
 */
export function deleteUser(id: string): Promise<void> {
    return requestDelete(`/admin/user/${encodeURIComponent(id)}`);
}

/** 用户绑定的角色 */
export interface UserRoleResponse {
    /** 角色编码 */
    code: string;
    /** 角色ID */
    id: number;
    /** 角色名称 */
    name: string;
}

export enum Status {
    Enabled = "enabled",
    Disabled = "disabled",
    Banned = "banned",
}

/** 系统用户响应（不含密码） */
export interface SysUserResponse {
    /** 头像 */
    avatar?: string | null;
    /** 预置账号标记（系统初始化写入，不允许删除） */
    builtIn: boolean;
    /** 创建时间（毫秒时间戳） */
    createdAt: number;
    /** 创建人用户ID */
    createdBy: string;
    /** 创建人显示名称；`created_by` 存的是用户 ID，未登记（如系统写入）时为空 */
    createdByName?: string | null;
    /** 所属域 */
    domain: string;
    /** 邮箱 */
    email?: string | null;
    /** 用户 ID */
    id: string;
    /** 昵称 */
    nickName: string;
    /** 手机号 */
    phoneNumber?: string | null;
    /** 已绑定的角色；登录时解析成 JWT 的 role 声明，改完需重新登录才会生效 */
    roles: UserRoleResponse[];
    /** 状态 */
    status: Status;
    /** 更新时间（毫秒时间戳） */
    updatedAt?: number | null;
    /** 更新人用户ID */
    updatedBy?: string | null;
    /** 用户名 */
    username: string;
}

/** 系统用户分页响应 */
export interface UserPageResponse {
    current: number;
    records: SysUserResponse[];
    size: number;
    total: number;
}

/** 更新系统用户 */
export interface UpdateUserRequest {
    /** 头像 */
    avatar?: string | null;
    /** 所属域 */
    domain: string;
    /** 邮箱 */
    email?: string | null;
    /** 昵称 */
    nickName: string;
    /** 密码 */
    password: string;
    /** 手机号 */
    phoneNumber?: string | null;
    /** 角色 ID 列表

创建时缺省表示不分配角色；更新时缺省（`None`）表示保持原有角色，
传空数组表示清空角色。 */
    roleIds?: number[] | null;
    /** 状态 */
    status: Status;
    /** 用户名 */
    username: string;
    /** 用户ID */
    id: string;
}

/** 创建系统用户 */
export interface CreateUserRequest {
    /** 头像 */
    avatar?: string | null;
    /** 所属域 */
    domain: string;
    /** 邮箱 */
    email?: string | null;
    /** 昵称 */
    nickName: string;
    /** 密码 */
    password: string;
    /** 手机号 */
    phoneNumber?: string | null;
    /** 角色 ID 列表

创建时缺省表示不分配角色；更新时缺省（`None`）表示保持原有角色，
传空数组表示清空角色。 */
    roleIds?: number[] | null;
    /** 状态 */
    status: Status;
    /** 用户名 */
    username: string;
}
