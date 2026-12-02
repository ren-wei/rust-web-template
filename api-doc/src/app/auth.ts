// 本文件由 scripts/generate.ts 从 openapi.json 自动生成，请勿手改

import { requestGet, requestPost, requestPut } from "../base";

/**
 * 修改密码
 * 已登录用户修改自己的密码。
 */
export function changePassword(body: ChangePasswordRequest): Promise<void> {
    return requestPost(`/app/v1/auth/change-password`, body);
}

/**
 * 用户登录
 * 用户登录并返回访问令牌。
 */
export function login(body: AppLoginRequest): Promise<AppAuthResponse> {
    return requestPost(`/app/v1/auth/login`, body);
}

/**
 * 退出登录
 * 注销当前访问令牌。
 */
export function logout(): Promise<void> {
    return requestPost(`/app/v1/auth/logout`);
}

/**
 * 更新个人资料
 * 更新当前用户的用户名显示名。用户名可重复，仅用于展示。
 */
export function updateProfile(body: UpdateProfileRequest): Promise<AppUserInfoResponse> {
    return requestPut(`/app/v1/auth/profile`, body);
}

/**
 * 刷新 Token
 * 使用刷新令牌获取新的访问令牌。
 */
export function refreshToken(body: RefreshTokenRequest): Promise<RefreshTokenResponse> {
    return requestPost(`/app/v1/auth/refresh`, body);
}

/**
 * 用户注册
 * 注册新用户；注册即登录，返回的令牌可直接当登录态使用。
 */
export function register(body: AppRegisterRequest): Promise<RegisterResponse> {
    return requestPost(`/app/v1/auth/register`, body);
}

/**
 * 重置密码
 * 通过验证码重置用户密码。
 */
export function resetPassword(body: ResetPasswordRequest): Promise<void> {
    return requestPost(`/app/v1/auth/reset-password`, body);
}

/**
 * 发送验证码
 * 向邮箱或手机号发送验证码。
 */
export function sendVerificationCode(body: SendVerificationCodeRequest): Promise<void> {
    return requestPost(`/app/v1/auth/send-verification-code`, body);
}

/**
 * 获取用户信息
 * 获取当前登录用户的详细信息。
 */
export function getUserInfo(): Promise<AppUserInfoResponse> {
    return requestGet(`/app/v1/auth/user-info`);
}

/** 修改密码请求（已登录用户） */
export interface ChangePasswordRequest {
    /** 新密码（6-100 个字符） */
    newPassword: string;
    /** 旧密码（6-100 个字符） */
    oldPassword: string;
}

/** 用户登录请求 */
export interface AppLoginRequest {
    /** 邮箱或手机号 */
    identifier: string;
    /** 密码（6-100 个字符） */
    password: string;
    /** 验证码（4-10 个字符） */
    verificationCode: string;
}

/** APP 认证响应 */
export interface AppAuthResponse {
    /** 令牌过期时间（秒） */
    expiresIn: number;
    /** 刷新令牌 */
    refreshToken: string;
    /** 访问令牌 */
    token: string;
    /** 令牌类型 */
    tokenType: string;
}

/** 更新个人资料请求 */
export interface UpdateProfileRequest {
    /** 用户名显示名（1-50 个字符，允许重复） */
    username: string;
}

/** APP 用户信息响应 */
export interface AppUserInfoResponse {
    /** 头像 */
    avatar: string;
    /** 邮箱 */
    email: string;
    /** 最后登录时间（时间戳，毫秒） */
    lastLoginAt: number;
    /** 手机号 */
    phoneNumber: string;
    /** 状态 */
    status: string;
    /** 用户ID */
    userId: number;
    /** 用户名 */
    username: string;
}

/** 刷新 Token 请求 */
export interface RefreshTokenRequest {
    /** 刷新令牌 */
    refreshToken: string;
}

/** Token 刷新响应 */
export interface RefreshTokenResponse {
    /** 令牌过期时间（秒） */
    expiresIn: number;
    /** 新的刷新令牌 */
    refreshToken: string;
    /** 新的访问令牌 */
    token: string;
    /** 令牌类型 */
    tokenType: string;
}

/** 用户注册请求 */
export interface AppRegisterRequest {
    /** 邮箱地址（可选） */
    email?: string | null;
    /** 密码（6-100 个字符） */
    password: string;
    /** 手机号（可选） */
    phoneNumber?: string | null;
    /** 用户名显示名（可选，1-50 个字符；不传则按邮箱/手机号生成默认值） */
    username?: string | null;
    /** 验证码（4-10 个字符） */
    verificationCode: string;
}

/** 用户注册响应 */
export interface RegisterResponse {
    /** 注册时间（时间戳，毫秒） */
    createdAt: number;
    /** 令牌过期时间（秒） */
    expiresIn: number;
    /** 刷新令牌 */
    refreshToken: string;
    /** 访问令牌（注册即登录） */
    token: string;
    /** 令牌类型 */
    tokenType: string;
    /** 用户ID */
    userId: number;
    /** 用户名 */
    username: string;
}

export enum ApiVerificationType {
    Email = "email",
    Sms = "sms",
}

/** 重置密码请求 */
export interface ResetPasswordRequest {
    /** 邮箱或手机号 */
    identifier: string;
    /** 新密码（6-100 个字符） */
    newPassword: string;
    /** 验证码 */
    verificationCode: string;
    /** 验证类型 */
    verificationType: ApiVerificationType;
}

export enum ApiVerificationPurpose {
    Register = "register",
    ResetPassword = "reset_password",
    BindEmail = "bind_email",
    BindPhone = "bind_phone",
    Login = "login",
}

/** 发送验证码请求 */
export interface SendVerificationCodeRequest {
    /** 用途 */
    purpose: ApiVerificationPurpose;
    /** 接收地址（邮箱或手机号） */
    target: string;
    /** 类型 */
    verificationType: ApiVerificationType;
}
