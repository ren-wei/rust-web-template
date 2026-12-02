// 本文件由 scripts/generate.ts 从 openapi.json 自动生成，请勿手改

import { requestGet, requestPut } from "../base";

/**
 * 查看系统配置
 */
export function getSystemConfig(): Promise<SystemConfigListResponse> {
    return requestGet(`/admin/settings/system`);
}

/**
 * 保存系统配置
 */
export function updateSystemConfig(body: UpdateSystemConfigRequest): Promise<SystemConfigListResponse> {
    return requestPut(`/admin/settings/system`, body);
}

/** 单个配置项响应 */
export interface SystemConfigItemResponse {
    /** 默认值（值为空 / 非法时后端回落的值） */
    defaultValue: string;
    description?: string | null;
    /** 是否开关项（后台渲染成开关，值只有 `true` / `false`） */
    isBool: boolean;
    /** 是否文本项（后台用文本域编辑；整数项用数字输入框） */
    isText: boolean;
    key: string;
    /** 整数项的展示单位（如 `小时` / `次`）；文本项与开关项为 null */
    unit?: string | null;
    /** 最近更新时间（毫秒时间戳），库里还没有这一行时为 null */
    updatedAt?: number | null;
    value: string;
}

/** 系统配置列表响应 */
export interface SystemConfigListResponse {
    items: SystemConfigItemResponse[];
}

/** 单个配置项 */
export interface SystemConfigItemRequest {
    /** 配置键，必须在可维护白名单内 */
    key: string;
    /** 配置值：整数项是 1 ~ 上限之间的整数，文本项是规范化后的 JSON 文本 */
    value: string;
}

/** 保存系统配置请求 */
export interface UpdateSystemConfigRequest {
    /** 待保存的配置项（未提及的键保持原值） */
    items: SystemConfigItemRequest[];
}
