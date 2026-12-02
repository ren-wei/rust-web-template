import { requestGet, requestPut } from "../base";

/**
 * 获取常量路由
 * @returns 常量路由列表
 */
export function getConstantRoutes(): Promise<MenuRoute[]> {
    return requestGet("/admin/route/getConstantRoutes");
}

/**
 * 获取菜单树
 * @returns 菜单树
 */
export function treeMenu(): Promise<MenuTree[]> {
    return requestGet("/admin/route/tree");
}

/**
 * 获取菜单列表
 * @returns 菜单列表
 */
export function getMenuList(): Promise<MenuTree[]> {
    return requestGet("/admin/route");
}

/**
 * 获取菜单详情
 * @param id 菜单ID
 * @returns 菜单详情
 */
export function getMenu(id: number): Promise<SysMenuModel> {
    return requestGet(`/admin/route/${id}`);
}

/**
 * 更新菜单
 * @param body 菜单更新参数
 * @returns 更新后的菜单
 */
export function updateMenu(body: UpdateMenuInput): Promise<SysMenuModel> {
    return requestPut("/admin/route", body);
}

/**
 * 获取角色菜单
 * @param roleId 角色ID
 * @returns 角色菜单ID列表
 */
export function getAuthRoutes(roleId: string): Promise<number[]> {
    return requestGet(`/admin/route/auth-route/${roleId}`);
}

/**
 * 菜单类型枚举
 */
export enum MenuType {
    /** 目录 */
    Directory = "directory",
    /** 菜单 */
    Menu = "menu",
}

/**
 * 状态枚举
 */
export enum Status {
    /** 已禁用 */
    Banned = "banned",
    /** 已停用 */
    Disabled = "disabled",
    /** 已启用 */
    Enabled = "enabled",
}

/**
 * 菜单基础输入
 */
export interface MenuInput {
    /** 菜单类型 */
    menu_type: MenuType;
    /** 菜单名称 */
    menu_name: string;
    /** 图标类型 */
    icon_type?: number;
    /** 图标 */
    icon?: string;
    /** 路由名称 */
    route_name: string;
    /** 路由路径 */
    route_path: string;
    /** 组件路径 */
    component: string;
    /** 路径参数 */
    path_param?: string;
    /** 状态 */
    status: Status;
    /** 激活的菜单 */
    active_menu?: string;
    /** 是否在菜单中隐藏 */
    hide_in_menu?: boolean;
    /** 父菜单ID */
    pid: string;
    /** 排序 */
    sequence: number;
    /** 国际化键 */
    i18n_key?: string;
    /** 是否缓存 */
    keep_alive?: boolean;
    /** 是否常量路由 */
    constant: boolean;
    /** 外链地址 */
    href?: string;
    /** 是否多标签 */
    multi_tab?: boolean;
}

/**
 * 更新菜单输入
 *
 * 后端更新菜单的报文里菜单字段是**展开**在同一层（`#[serde(flatten)]`），不嵌套在 `menu` 里
 */
export interface UpdateMenuInput extends MenuInput {
    /** 菜单ID */
    id: number;
}

/**
 * 路由元数据
 */
export interface RouteMeta {
    /** 标题 */
    title: string;
    /** 国际化键 */
    i18nKey?: string;
    /** 是否缓存 */
    keepAlive?: boolean;
    /** 是否常量路由 */
    constant: boolean;
    /** 图标 */
    icon?: string;
    /** 排序 */
    order: number;
    /** 外链地址 */
    href?: string;
    /** 是否在菜单中隐藏 */
    hideInMenu?: boolean;
    /** 激活的菜单 */
    activeMenu?: string;
    /** 是否多标签 */
    multiTab?: boolean;
}

/**
 * 菜单路由
 */
export interface MenuRoute {
    /** 路由名称 */
    name: string;
    /** 路由路径 */
    path: string;
    /** 组件路径 */
    component: string;
    /** 元数据 */
    meta: RouteMeta;
    /** 子路由 */
    children?: MenuRoute[];
    /** 路由ID */
    id: number;
    /** 父路由ID */
    pid: string;
}

/**
 * 菜单树
 */
export interface MenuTree {
    /** 菜单ID */
    id: number;
    /** 父菜单ID */
    pid: string;
    /** 菜单类型 */
    menuType: MenuType;
    /** 菜单名称 */
    menuName: string;
    /** 图标类型 */
    iconType?: number;
    /** 图标 */
    icon?: string;
    /** 路由名称 */
    routeName: string;
    /** 路由路径 */
    routePath: string;
    /** 组件路径 */
    component: string;
    /** 路径参数 */
    pathParam?: string;
    /** 状态 */
    status: Status;
    /** 激活的菜单 */
    activeMenu?: string;
    /** 是否在菜单中隐藏 */
    hideInMenu?: boolean;
    /** 排序 */
    sequence: number;
    /** 国际化键 */
    i18nKey?: string;
    /** 是否缓存 */
    keepAlive?: boolean;
    /** 是否常量路由 */
    constant: boolean;
    /** 外链地址 */
    href?: string;
    /** 是否多标签 */
    multiTab?: boolean;
    /** 创建时间 */
    createdAt: number;
    /** 创建人 */
    createdBy: string;
    /** 更新时间 */
    updatedAt?: number;
    /** 更新人 */
    updatedBy?: string;
    /** 子菜单 */
    children?: MenuTree[];
}

/**
 * 菜单模型
 */
export interface SysMenuModel {
    /** 菜单ID */
    id: number;
    /** 菜单类型 */
    menu_type: MenuType;
    /** 菜单名称 */
    menu_name: string;
    /** 图标类型 */
    icon_type?: number;
    /** 图标 */
    icon?: string;
    /** 路由名称 */
    route_name: string;
    /** 路由路径 */
    route_path: string;
    /** 组件路径 */
    component: string;
    /** 路径参数 */
    path_param?: string;
    /** 状态 */
    status: Status;
    /** 激活的菜单 */
    active_menu?: string;
    /** 是否在菜单中隐藏 */
    hide_in_menu?: boolean;
    /** 父菜单ID */
    pid: string;
    /** 排序 */
    sequence: number;
    /** 国际化键 */
    i18n_key?: string;
    /** 是否缓存 */
    keep_alive?: boolean;
    /** 是否常量路由 */
    constant: boolean;
    /** 外链地址 */
    href?: string;
    /** 是否多标签 */
    multi_tab?: boolean;
    /** 创建时间 */
    created_at: number;
    /** 创建人 */
    created_by: string;
    /** 更新时间 */
    updated_at?: number;
    /** 更新人 */
    updated_by?: string;
}
