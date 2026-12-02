import type { TagProps } from "naive-ui";

/** 账号/域/角色/菜单等模块共用的启用状态 */
export type Status = "enabled" | "disabled" | "banned";

const statusLabelMap: Record<string, string> = {
    enabled: "启用",
    disabled: "停用",
    banned: "禁用",
    active: "有效",
    inactive: "失效",
    expired: "已过期",
    revoked: "已撤销",
    collecting: "收集中",
    deleted: "已删除",
    ended: "已结束",
    pending: "处理中",
    downloading: "下载中",
    completed: "已完成",
    cancelled: "已取消",
    success: "成功",
    failed: "失败",
};

const statusTypeMap: Record<string, TagProps["type"]> = {
    enabled: "success",
    active: "info",
    downloading: "info",
    completed: "success",
    success: "success",
    collecting: "success",
    disabled: "warning",
    banned: "error",
    expired: "warning",
    cancelled: "error",
    revoked: "error",
    failed: "error",
};

export function statusLabel(status?: string | null): string {
    if (!status) return "-";
    return statusLabelMap[status] ?? status;
}

export function statusType(status?: string | null): TagProps["type"] {
    if (!status) return "default";
    return statusTypeMap[status] ?? "default";
}
