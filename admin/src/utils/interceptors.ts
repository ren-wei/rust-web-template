import { useAuthStore } from "@/stores/auth";
import { axiosInstance } from "api-doc";
import axios from "axios";
import router from "@/router";
import { API_BASE_URL, apiUrl } from "@/utils/api-base";

axiosInstance.defaults.baseURL = API_BASE_URL || undefined;

interface ApiEnvelope<T> {
    code: number;
    data?: T;
    msg?: string;
    success?: boolean;
}

interface AdminRefreshResponse {
    token: string;
    refresh_token: string;
}

type RetryableConfig = {
    __retryAfterRefresh?: boolean;
};

let refreshPromise: Promise<string> | null = null;

/** 请求地址是不是管理端接口（兼容绝对地址） */
function isAdminRequest(url: string): boolean {
    try {
        const path = new URL(url, API_BASE_URL || window.location.origin).pathname;
        return path === "/admin" || path.startsWith("/admin/");
    } catch {
        return url === "/admin" || url.startsWith("/admin/");
    }
}

function getErrorMessage(error: any): string {
    if (error.message && error.message !== "Request failed") {
        return error.message;
    }
    if (error.response?.data?.msg) {
        return error.response.data.msg;
    }
    if (error.response?.status) {
        const status = error.response.status;
        switch (status) {
            case 400:
                return "请求参数错误";
            case 401:
                return "未授权，请重新登录";
            case 403:
                return "拒绝访问";
            case 404:
                return "请求地址不存在";
            case 408:
                return "请求超时";
            case 500:
                return "服务器内部错误";
            case 501:
                return "服务未实现";
            case 502:
                return "网关错误";
            case 503:
                return "服务不可用";
            case 504:
                return "网关超时";
            case 505:
                return "HTTP版本不支持";
            default:
                return `请求失败 (${status})`;
        }
    }
    if (error.message?.includes("Network Error")) {
        return "网络连接失败，请检查网络";
    }
    if (error.message?.includes("timeout")) {
        return "请求超时，请稍后重试";
    }
    return error.message || "请求失败，请稍后重试";
}

/** 合并并发 401：同一时刻只发一个刷新请求，其余请求等它完成后一起重试 */
function refreshAdminToken(): Promise<string> {
    if (!refreshPromise) {
        refreshPromise = (async() => {
            const authStore = useAuthStore();
            const refreshToken = authStore.getRefreshToken();
            if (!refreshToken) {
                throw new Error("缺少刷新令牌");
            }

            // 刷新接口是公开路由，用独立 axios 调用，避免再次进入 401 拦截逻辑
            const response = await axios.post<ApiEnvelope<AdminRefreshResponse>>(
                apiUrl("/admin/auth/refresh"),
                { refreshToken },
            );
            const payload = response.data;
            if (payload.code !== 200 || !payload.data?.token || !payload.data?.refresh_token) {
                throw new Error(payload.msg || "刷新登录态失败");
            }

            authStore.setTokens(payload.data.token, payload.data.refresh_token);
            return payload.data.token;
        })().finally(() => {
            refreshPromise = null;
        });
    }
    return refreshPromise;
}

axiosInstance.interceptors.response.use(
    response => response,
    async error => {
        const authStore = useAuthStore();
        const currentRoute = router.currentRoute.value;
        const onAdminPage = currentRoute.matched.some(record => record.meta?.requiresAuth === true);
        const adminRequest = isAdminRequest(error.config?.url ?? "");
        const config = error.config as
            | (typeof error.config & RetryableConfig)
            | undefined;
        const isUnauthorized = error.response?.status === 401;

        // 管理端访问令牌过期时先刷新，再原样重试一次；前台用户接口仍按原逻辑处理
        if (
            isUnauthorized
            && config
            && !config.__retryAfterRefresh
            && (adminRequest || onAdminPage)
            && authStore.isAdminSession()
            && authStore.getRefreshToken()
        ) {
            config.__retryAfterRefresh = true;
            try {
                const token = await refreshAdminToken();
                config.headers.Authorization = `Bearer ${token}`;
                return axiosInstance(config);
            } catch {
                // 刷新失败：按登录态失效处理
            }
        }

        if (isUnauthorized) {
            if (adminRequest || onAdminPage) {
                authStore.clearToken();
                window.$message?.error("登录已失效，请重新登录");

                if (currentRoute.path !== "/login") {
                    void router.replace({
                        path: "/login",
                        query: { redirect: currentRoute.fullPath },
                    });
                }
            }

            return Promise.reject(error);
        }

        const message = getErrorMessage(error);
        window.$message?.error(message);

        return Promise.reject(error);
    },
);

axiosInstance.interceptors.request.use(
    config => {
        const authStore = useAuthStore();
        const token = authStore.getToken();
        if (token) {
            config.headers.Authorization = `Bearer ${token}`;
        }
        return config;
    },
    error => Promise.reject(error),
);

export default axiosInstance;
