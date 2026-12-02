import type { Component } from "vue";
import {
    SpeedometerOutline,
    PeopleOutline,
    ShieldCheckmarkOutline,
    BusinessOutline,
    AppsOutline,
    SettingsOutline,
    TimeOutline,
    KeyOutline,
    BugOutline,
    TerminalOutline,
} from "@vicons/ionicons5";

export interface AdminMenuChild {
    key: string;
    path: string;
    label: string;
    icon?: Component;
    mock?: boolean;
}

export interface AdminMenuGroup {
    key: string;
    label: string;
    children: AdminMenuChild[];
}

export const adminMenuGroups: AdminMenuGroup[] = [
    {
        key: "overview",
        label: "系统概览",
        children: [{ key: "/", path: "/", label: "概览看板", icon: SpeedometerOutline }],
    },
    {
        key: "users",
        label: "平台用户",
        children: [
            { key: "/business/users", path: "/business/users", label: "用户管理", icon: PeopleOutline },
        ],
    },
    {
        key: "settings",
        label: "系统设置",
        children: [
            { key: "/settings/system", path: "/settings/system", label: "系统配置", icon: SettingsOutline },
        ],
    },
    {
        key: "system",
        label: "系统管理",
        children: [
            { key: "/system/user", path: "/system/user", label: "系统账号", icon: PeopleOutline },
            { key: "/system/role", path: "/system/role", label: "角色管理", icon: ShieldCheckmarkOutline },
            { key: "/system/route", path: "/system/route", label: "菜单/路由管理", icon: KeyOutline },
            { key: "/system/api-endpoint", path: "/system/api-endpoint", label: "接口权限", icon: BugOutline },
            { key: "/system/domain", path: "/system/domain", label: "域管理", icon: BusinessOutline },
            { key: "/system/organization", path: "/system/organization", label: "组织管理", icon: AppsOutline },
            { key: "/system/access-key", path: "/system/access-key", label: "访问密钥", icon: KeyOutline },
        ],
    },
    {
        key: "audit",
        label: "审计",
        children: [
            { key: "/audit/login-log", path: "/audit/login-log", label: "登录日志", icon: TimeOutline },
            { key: "/audit/operation-log", path: "/audit/operation-log", label: "操作日志", icon: BugOutline },
            { key: "/audit/system-log", path: "/audit/system-log", label: "系统日志", icon: TerminalOutline },
        ],
    },
];

