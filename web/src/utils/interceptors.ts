import { useAuthStore } from "@/stores/auth";
import { axiosInstance } from "api-doc";
import axios from "axios";
import { showToast } from "vant";
import router from "@/router";
import { API_BASE_URL, apiUrl } from "@/utils/api-base";
import { resetClientCache } from "@/utils/query-client";
import { authUrlWithRedirect, isAuthPath } from "@/utils/auth-redirect";
import { slsLog } from "@/utils/sls";

axiosInstance.defaults.baseURL = API_BASE_URL || undefined;

interface ApiEnvelope<T> {
    code: number;
    data?: T;
    msg?: string;
    success?: boolean;
}

interface RefreshTokenResponse {
    token: string;
    refreshToken: string;
}

type RetryableConfig = {
    __retryAfterRefresh?: boolean;
    /** 请求发出时刻（performance.now），响应与错误都要算耗时 */
    __startAt?: number;
};

/** 只留路径、去掉 query：日志能定位接口，又不会把令牌一类的参数带进去 */
function apiPath(url?: unknown): string {
    if (typeof url !== "string" || !url) return "-";
    try {
        return new URL(url, location.origin).pathname;
    } catch {
        return url.split("?")[0];
    }
}

let refreshPromise: Promise<string> | null = null;
let lastSessionExpiredToastAt = 0;
/** 并发 401 只处理一次，避免清缓存 / 重挂载 / 再请求形成循环 */
let redirectingToAuth = false;

// 获取错误消息
function getErrorMessage(error: any): string {
    // 网关 / 服务端异常不把 axios 的原始状态信息暴露给用户
    if (Number(error.response?.status) >= 500) {
        return "服务器开小差了，请稍后再试";
    }

    // 有服务器响应时，原样显示后端返回的错误信息。
    if (error.response) {
        return error.response.data?.msg || "请求失败";
    }

    // 无服务器响应时，才由前端判断连接失败原因。
    if (error.message?.includes("timeout")) {
        return "请求超时，请稍后重试";
    }

    return "服务器连接失败，请稍后重试";
}

/** 合并并发 401：同一时刻只发一个刷新请求，其余请求等它完成后一起重试 */
function refreshAccessToken(): Promise<string> {
    if (!refreshPromise) {
        refreshPromise = (async() => {
            const authStore = useAuthStore();
            const refreshToken = authStore.getRefreshToken();
            if (!refreshToken) {
                throw new Error("缺少刷新令牌");
            }

            // 刷新接口是公开路由，用独立 axios 调用，避免再次进入 401 拦截逻辑
            const response = await axios.post<ApiEnvelope<RefreshTokenResponse>>(
                apiUrl("/app/v1/auth/refresh"),
                { refreshToken },
            );
            const payload = response.data;
            if (payload.code !== 200 || !payload.data?.token || !payload.data?.refreshToken) {
                throw new Error(payload.msg || "刷新登录态失败");
            }

            authStore.setTokens(payload.data.token, payload.data.refreshToken);
            return payload.data.token;
        })().finally(() => {
            refreshPromise = null;
        });
    }
    return refreshPromise;
}

function showAuthNotice(message: string) {
    const now = Date.now();
    if (now - lastSessionExpiredToastAt <= 1500) return;
    lastSessionExpiredToastAt = now;
    showToast(message);
}

/**
 * 登录态失效：先清 token 并只跳转一次登录页。
 * 缓存要等登录页真正挂载后再清，否则当前页面的查询观察者会立刻重新发起请求。
 */
function redirectToAuth(message: string) {
    const authStore = useAuthStore();
    authStore.clearToken();
    showAuthNotice(message);

    const current = router.currentRoute.value;
    if (redirectingToAuth || isAuthPath(current.path)) return;

    redirectingToAuth = true;
    void router.replace(authUrlWithRedirect(current.fullPath)).finally(() => {
        resetClientCache();
        redirectingToAuth = false;
    });
}

// 添加响应拦截器 - 在 api-doc 的拦截器之后执行
axiosInstance.interceptors.response.use(
    response => {
        // 慢请求观测：成功但超过 2s 的请求单独报一条，用于盯链路劣化
        const startAt = (response.config as RetryableConfig | undefined)?.__startAt;
        const dur = startAt === undefined ? undefined : Math.round(performance.now() - startAt);
        if (dur !== undefined && dur > 2000) {
            slsLog("api-slow", {
                level: "warn",
                msg: `slow request ${dur}ms`,
                api: apiPath(response.config.url),
                method: String(response.config.method ?? "").toUpperCase(),
                status: response.status,
                dur,
            }, { throttleMs: 10_000 });
        }
        return response;
    },
    async error => {
        const authStore = useAuthStore();
        const config = error.config as
            | (typeof error.config & RetryableConfig)
            | undefined;
        const isUnauthorized = error.response?.status === 401;

        // 访问令牌过期时先尝试用刷新令牌换新，再原样重试一次
        if (isUnauthorized && config && !config.__retryAfterRefresh && authStore.getRefreshToken()) {
            config.__retryAfterRefresh = true;
            try {
                const token = await refreshAccessToken();
                config.headers.Authorization = `Bearer ${token}`;
                return axiosInstance(config);
            } catch {
                // 刷新失败：按登录态失效处理。这是登录态丢死的终态，值得留痕
                slsLog("auth-flow", {
                    level: "warn",
                    msg: "refresh token failed, forcing re-login",
                    api: apiPath(config?.url),
                }, { throttleMs: 30_000 });
            }
        }

        if (isUnauthorized) {
            const current = router.currentRoute.value;
            const requiresAuth = current.matched.some(record => record.meta.requiresAuth === true);

            // 公开页不套登录守卫：过期令牌只清掉，页面继续按访客身份工作
            if (!requiresAuth && !isAuthPath(current.path)) {
                authStore.clearToken();
            } else if (!authStore.getToken()) {
                redirectToAuth("请先登录");
            } else {
                redirectToAuth("登录已失效，请重新登录");
            }
            return Promise.reject(error);
        }

        // 统一出口的非 401 错误都上报：5xx / 无响应是真故障（error），
        // 4xx 业务拦截按 warn 上报，方便看拒绝分布
        const status = Number(error.response?.status);
        const startAt = config?.__startAt;
        slsLog("api-error", {
            level: !error.response || status >= 500 ? "error" : "warn",
            msg: error.response?.data?.msg || error.message,
            api: apiPath(config?.url),
            method: String(config?.method ?? "").toUpperCase(),
            status: status || undefined,
            code: error.response?.data?.code,
            dur: startAt === undefined ? undefined : Math.round(performance.now() - startAt),
        }, { throttleMs: 30_000 });

        // 需要按业务错误码做专门交互（引导弹窗等）时，在这里按 code 分支处理
        showToast(getErrorMessage(error));
        return Promise.reject(error);
    },
);

// 请求拦截器
axiosInstance.interceptors.request.use(
    config => {
        const authStore = useAuthStore();
        const token = authStore.getToken();
        if (token) {
            config.headers.Authorization = `Bearer ${token}`;
        }
        (config as RetryableConfig).__startAt = performance.now();
        return config;
    },
    error => {
        // 对请求错误做些什么
        showToast("请求发送失败");
        return Promise.reject(error);
    },
);

export default axiosInstance;
