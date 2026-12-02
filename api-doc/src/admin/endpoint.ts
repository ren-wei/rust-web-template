import { requestGet, PageRequest } from "../base";

/**
 * 获取接口端点分页列表
 * @param params 分页查询参数
 * @returns 分页接口端点列表
 */
export function getPaginatedEndpoints(params: EndpointPageRequest): Promise<PaginatedData<SysEndpointModel>> {
    return requestGet("/admin/api-endpoint", params);
}

/**
 * 获取角色的API权限
 * @param roleCode 角色编码
 * @returns 角色API权限列表
 */
export function getAuthEndpoints(roleCode: string): Promise<Record<string, string>[]> {
    return requestGet(`/admin/api-endpoint/auth-api-endpoint/${roleCode}`);
}

/**
 * 获取接口端点树
 * @returns 接口端点树
 */
export function treeEndpoint(): Promise<EndpointTree[]> {
    return requestGet("/admin/api-endpoint/tree");
}

/**
 * 接口端点分页查询请求
 */
export interface EndpointPageRequest extends PageRequest {
    /** 搜索关键词 */
    keywords?: string;
}

/**
 * 接口端点模型
 */
export interface SysEndpointModel {
    /** 端点ID */
    id: string;
    /** 路径 */
    path: string;
    /** HTTP方法 */
    method: string;
    /** 动作 */
    action: string;
    /** 资源 */
    resource: string;
    /** 控制器 */
    controller: string;
    /** 描述 */
    summary?: string;
    /** 创建时间 */
    created_at: number;
    /** 更新时间 */
    updated_at?: number;
}

/**
 * 接口端点树
 */
export interface EndpointTree {
    /** 端点ID */
    id: string;
    /** 路径 */
    path: string;
    /** HTTP方法 */
    method: string;
    /** 动作 */
    action: string;
    /** 资源 */
    resource: string;
    /** 控制器 */
    controller: string;
    /** 描述 */
    summary?: string;
    /** 子节点 */
    children?: EndpointTree[];
}

/**
 * 分页数据包装
 */
export interface PaginatedData<T> {
    /** 当前页码 */
    current: number;
    /** 每页大小 */
    size: number;
    /** 总记录数 */
    total: number;
    /** 数据列表 */
    records: T[];
}
