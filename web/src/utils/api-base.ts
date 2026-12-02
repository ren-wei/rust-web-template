const configured = import.meta.env.VITE_API_BASE_URL?.trim() ?? "";

/**
 * 开发态返回空串，继续走 Vite dev server 的同域代理；
 * 构建产物使用绝对 API 基址。空串也用于回滚到同域反代。
 */
export const API_BASE_URL = import.meta.env.DEV
    ? ""
    : configured.replace(/\/+$/, "");

export function apiUrl(path: string): string {
    return `${API_BASE_URL}${path.startsWith("/") ? path : `/${path}`}`;
}
