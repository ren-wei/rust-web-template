import { defineStore } from "pinia";
import { ref } from "vue";

const TOKEN_KEY = "token";
const REFRESH_TOKEN_KEY = "refresh_token";

export interface AdminProfile {
    userId: string;
    userName: string;
    roles: string[];
}

/** 不验签，只读 JWT 的 `aud`：前端只用来区分管理端与前台登录态 */
function tokenAudience(token: string | null): string | null {
    if (!token) return null;

    const payload = token.split(".")[1];
    if (!payload) return null;

    try {
        const base64 = payload.replace(/-/g, "+").replace(/_/g, "/");
        const padded = base64.padEnd(Math.ceil(base64.length / 4) * 4, "=");
        const bytes = Uint8Array.from(atob(padded), char => char.charCodeAt(0));
        const claims = JSON.parse(new TextDecoder().decode(bytes)) as { aud?: unknown };
        return typeof claims.aud === "string" ? claims.aud : null;
    } catch {
        return null;
    }
}

export const useAuthStore = defineStore("auth", () => {
    const token = ref<string | null>(localStorage.getItem(TOKEN_KEY));
    const refreshToken = ref<string | null>(localStorage.getItem(REFRESH_TOKEN_KEY));
    const profile = ref<AdminProfile | null>(null);

    const getToken = () => token.value;
    const getRefreshToken = () => refreshToken.value;

    const setTokens = (newToken: string, newRefreshToken: string) => {
        token.value = newToken;
        refreshToken.value = newRefreshToken;
        localStorage.setItem(TOKEN_KEY, newToken);
        localStorage.setItem(REFRESH_TOKEN_KEY, newRefreshToken);
    };

    const clearToken = () => {
        token.value = null;
        refreshToken.value = null;
        profile.value = null;
        localStorage.removeItem(TOKEN_KEY);
        localStorage.removeItem(REFRESH_TOKEN_KEY);
    };

    const setProfile = (data: AdminProfile) => {
        profile.value = data;
    };

    const getProfile = () => profile.value;

    const isLoggedIn = () => Boolean(token.value);

    /** 当前令牌是不是后台（管理端）令牌 */
    const isAdminSession = () => tokenAudience(token.value) === "management_platform";

    return {
        token,
        profile,
        getToken,
        getRefreshToken,
        setTokens,
        clearToken,
        setProfile,
        getProfile,
        isLoggedIn,
        isAdminSession,
    };
});
