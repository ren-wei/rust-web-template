<script setup lang="ts">
import { computed } from "vue";
import { useRoute, useRouter } from "vue-router";
import { showConfirmDialog } from "vant";
import { useProfileStore } from "@/parts/profile/stores/profile";
import { useTopNavStore } from "@/stores/top-nav";
import { goBack } from "@/utils/navigation";
import ActionMenu from "@/components/action-menu.vue";

const route = useRoute();
const router = useRouter();
const profileStore = useProfileStore();
const topNavStore = useTopNavStore();

/** 底部 tab 之外的页面才需要返回按钮 */
const TAB_ROUTES = ["/dashboard", "/profile"];

/** 桌面顶栏的面包屑：一级路径归属 + 页面标题 */
const routeMeta: Record<string, { parent: string; title: string }> = {
    "/dashboard": { parent: "工作台", title: "概览" },
    "/profile": { parent: "我的", title: "个人中心" },
    "/profile/edit": { parent: "我的", title: "编辑资料" },
    "/profile/account-security": { parent: "我的", title: "账号安全" },
};

const fallbackMeta = computed(() => ({ parent: "工作台", title: topNavStore.title }));
const meta = computed(() => routeMeta[route.path] ?? fallbackMeta.value);
const showBack = computed(() => !TAB_ROUTES.includes(route.path));
const avatarText = computed(() => profileStore.avatarText || "?");

/** topNavStore 是全局状态，离开「我的」后不能把设置齿轮一起带到二级页 */
const contextAction = computed(() => (
    route.path === "/profile" && topNavStore.rightIcon
        ? { icon: topNavStore.rightIcon, onClick: topNavStore.onRightClick }
        : null
));

const accountActions = [
    { key: "profile", name: "个人中心" },
    { key: "logout", name: "退出登录", color: "#EF4444" },
];

const onAccountAction = async(key: string) => {
    if (key === "profile") {
        router.push("/profile");
        return;
    }
    if (key !== "logout") return;

    try {
        await showConfirmDialog({
            title: "退出登录",
            message: "退出后需要重新登录才能继续使用工作台。",
            confirmButtonText: "退出登录",
            confirmButtonColor: "#EF4444",
        });
    } catch {
        return;
    }

    await profileStore.logout();
    router.replace("/auth/login");
};

const onBack = () => {
    goBack();
};
</script>

<template>
    <header class="relative z-10 hidden h-16 shrink-0 items-center gap-4 border-b border-[#E5E7EB]/75 bg-white/70 px-7 backdrop-blur-xl lg:flex">
        <button
            v-if="showBack"
            type="button"
            class="flex h-[34px] w-[34px] shrink-0 items-center justify-center rounded-[10px] border border-[#E7EAF0] bg-white text-[#667085] transition-colors hover:text-[#111827]"
            aria-label="返回"
            @click="onBack"
        >
            <van-icon name="arrow-left" size="16px" />
        </button>

        <div class="flex min-w-[150px] items-center gap-1.5 text-[12px] text-[#98A2B3]">
            <b class="text-[12px] font-semibold text-[#111827]">{{ meta.parent }}</b>
            <van-icon name="arrow" size="11px" />
            <span class="truncate">{{ meta.title }}</span>
        </div>

        <div class="ml-auto flex items-center gap-2">
            <button
                v-if="contextAction"
                type="button"
                class="flex h-[38px] w-[38px] items-center justify-center rounded-[11px] border border-[#E7EAF0] bg-white text-[#667085] transition-colors hover:text-[#111827]"
                :aria-label="contextAction.icon"
                @click="contextAction.onClick?.()"
            >
                <van-icon :name="contextAction.icon" size="18px" />
            </button>

            <ActionMenu :actions="accountActions" @select="onAccountAction">
                <template #trigger="{ open }">
                    <button
                        type="button"
                        class="flex h-[38px] w-[38px] items-center justify-center overflow-hidden rounded-full bg-[#111827] text-[12px] font-semibold text-white"
                        aria-label="账号菜单"
                        @click.stop="open"
                    >
                        <img
                            v-if="profileStore.userInfo?.avatar"
                            :src="profileStore.userInfo.avatar"
                            :alt="profileStore.displayName || '头像'"
                            class="h-full w-full object-cover"
                        >
                        <span v-else>{{ avatarText }}</span>
                    </button>
                </template>
            </ActionMenu>
        </div>
    </header>
</template>
