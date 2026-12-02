import { computed, ref } from "vue";
import { defineStore } from "pinia";
import { AppAuthApi } from "api-doc";
import { showToast } from "vant";
import { useAuthStore } from "@/stores/auth";
import { formatPastTime } from "@/utils/format";
import { resetClientCache } from "@/utils/query-client";

export const useProfileStore = defineStore("profile", () => {
    const userInfo = ref<AppAuthApi.AppUserInfoResponse | null>(null);
    const isLoading = ref(false);
    const isLoaded = ref(false);
    // 桌面侧栏与「我的」页会同时请求：共用同一个进行中的请求，避免首屏重复打接口
    let inflight: Promise<void> | null = null;

    /** 用户名是用户可编辑的显示名 */
    const displayName = computed(() => userInfo.value?.username?.trim() || "");
    /** 没有头像时用名字首字兜底 */
    const avatarText = computed(() => displayName.value.slice(0, 1).toUpperCase());
    const hasAvatar = computed(() => !!userInfo.value?.avatar);
    /** 邮箱优先，其次手机号 */
    const contact = computed(() => {
        const info = userInfo.value;
        if (!info) {
            return "";
        }
        return info.email || info.phoneNumber || "未绑定邮箱和手机号";
    });

    /** 后端返回 Enabled / Disabled / Banned */
    const isBanned = computed(() => !!userInfo.value && userInfo.value.status.toLowerCase() !== "enabled");
    const lastLoginText = computed(() => (
        userInfo.value?.lastLoginAt ? formatPastTime(userInfo.value.lastLoginAt) : ""
    ));

    const fetchProfile = async() => {
        if (inflight) return inflight;

        inflight = (async() => {
            isLoading.value = true;
            try {
                userInfo.value = await AppAuthApi.getUserInfo();
                // 只有成功拿到数据才算已加载；未登录 / 网络失败时保持 false，
                // 登录后侧栏挂载时才会重新请求，而不是一直展示旧值直到刷新页面。
                isLoaded.value = true;
            } catch (error) {
                console.error("获取个人信息失败:", error);
                showToast("获取个人信息失败");
            } finally {
                isLoading.value = false;
            }
        })();

        try {
            await inflight;
        } finally {
            inflight = null;
        }
    };

    const logout = async() => {
        try {
            await AppAuthApi.logout();
        } catch (error) {
            // 令牌可能已失效，本地仍然按退出处理
            console.error("退出登录失败:", error);
        } finally {
            useAuthStore().clearToken();
            resetClientCache();
            userInfo.value = null;
            isLoaded.value = false;
        }
    };

    const updateUsername = async(username: string) => {
        const info = await AppAuthApi.updateProfile({ username });
        userInfo.value = info;
        return info;
    };

    return {
        userInfo,
        isLoading,
        isLoaded,
        displayName,
        avatarText,
        hasAvatar,
        contact,
        isBanned,
        lastLoginText,
        fetchProfile,
        updateUsername,
        logout,
    };
});
