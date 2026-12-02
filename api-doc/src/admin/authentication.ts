import { requestGet, requestPost } from "../base";

/**
 * 用户登录
 * @param body 登录参数
 * @returns 登录结果（包含token）
 */
export function login(body: LoginInput): Promise<AuthOutput> {
    return requestPost("/admin/auth/login", body);
}

/**
 * 获取当前用户信息
 * @returns 用户信息
 */
export function getUserInfo(): Promise<UserInfoOutput> {
    return requestGet("/admin/auth/getUserInfo");
}

/**
 * 获取当前用户路由
 * @returns 用户路由
 */
export function getUserRoutes(): Promise<UserRoute> {
    return requestGet("/admin/auth/getUserRoutes");
}

/**
 * 分配权限
 * @param body 权限分配参数
 * @returns 分配结果
 */
export function assignPermission(body: AssignPermissionDto): Promise<void> {
    return requestPost("/admin/authorization/assign-permission", body);
}

/**
 * 分配路由
 * @param body 路由分配参数
 * @returns 分配结果
 */
export function assignRoutes(body: AssignRouteDto): Promise<void> {
    return requestPost("/admin/authorization/assign-routes", body);
}

/**
 * 登录输入
 */
export interface LoginInput {
    /** 用户名/邮箱/手机号 */
    identifier: string;
    /** 密码 */
    password: string;
}

/**
 * 认证输出
 */
export interface AuthOutput {
    /** 访问令牌 */
    token: string;
    /** 刷新令牌 */
    refresh_token: string;
}

/**
 * 用户信息输出
 */
export interface UserInfoOutput {
    /** 用户ID */
    userId: string;
    /** 用户名 */
    userName: string;
    /** 角色列表 */
    roles: string[];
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
 * 用户路由
 */
export interface UserRoute {
    /** 路由列表 */
    routes: MenuRoute[];
    /** 首页路由 */
    home: string;
}

/**
 * 分配权限DTO
 */
export interface AssignPermissionDto {
    /** 域名 */
    domain: string;
    /** 角色ID */
    roleId: string;
    /** 权限列表 */
    permissions: string[];
}

/**
 * 分配路由DTO
 */
export interface AssignRouteDto {
    /** 域名 */
    domain: string;
    /** 角色ID */
    roleId: string;
    /** 路由ID列表 */
    routeIds: number[];
}
