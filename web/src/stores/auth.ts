import { defineStore } from "pinia";
import { ref } from "vue";

const TOKEN_KEY = "auth_token";
const REFRESH_TOKEN_KEY = "auth_refresh_token";

export const useAuthStore = defineStore("auth", () => {
    const token = ref("");
    const refreshToken = ref("");

    const setTokens = (newToken: string, newRefreshToken: string) => {
        token.value = newToken;
        refreshToken.value = newRefreshToken;
        localStorage.setItem(TOKEN_KEY, newToken);
        localStorage.setItem(REFRESH_TOKEN_KEY, newRefreshToken);
    };

    const getToken = () => {
        if (!token.value) {
            token.value = localStorage.getItem(TOKEN_KEY) || "";
        }
        return token.value;
    };

    const getRefreshToken = () => {
        if (!refreshToken.value) {
            refreshToken.value = localStorage.getItem(REFRESH_TOKEN_KEY) || "";
        }
        return refreshToken.value;
    };

    const clearToken = () => {
        token.value = "";
        refreshToken.value = "";
        localStorage.removeItem(TOKEN_KEY);
        localStorage.removeItem(REFRESH_TOKEN_KEY);
    };

    return { setTokens, getToken, getRefreshToken, clearToken };
});
