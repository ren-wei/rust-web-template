// 本文件由 scripts/generate.ts 从 openapi.json 自动生成，请勿手改

import { requestGet, requestPost } from "../base";

/**
 * 撤销注销申请
 * 冻结期内可撤销；清空生效时间并保留撤销时间供审计。已结束的链接与任务不会恢复。
 */
export function cancelDeletion(): Promise<AccountDeletionStatusOutput | null> {
    return requestPost(`/app/v1/account/delete/cancel`);
}

/**
 * 申请注销账号
 * 校验密码与「注销账号」确认文本；进入 7 天冻结期，立即撤销公开链接、取消未完成任务并清理登录态。
 */
export function requestDeletion(body: RequestAccountDeletionRequest): Promise<AccountDeletionStatusOutput | null> {
    return requestPost(`/app/v1/account/delete/request`, body);
}

/**
 * 查询账号注销状态
 * `none` 未申请；`pending` 冻结中；`deleted` 已完成。冻结期内仍可登录并只读访问。
 */
export function getDeletionStatus(): Promise<AccountDeletionStatusOutput | null> {
    return requestGet(`/app/v1/account/delete/status`);
}

export interface AccountDeletionStatusOutput {
    cancelledAt?: number | null;
    effectiveAt?: number | null;
    requestedAt?: number | null;
    /** `none` / `pending` / `deleted` */
    status: string;
}

export interface RequestAccountDeletionRequest {
    /** 必须为「注销账号」 */
    confirmText: string;
    password: string;
    reason?: string | null;
}
