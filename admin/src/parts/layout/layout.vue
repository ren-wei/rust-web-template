<script setup lang="ts">
import {
    NLayout,
    NLayoutSider,
    NLayoutHeader,
    NLayoutContent,
    NMenu,
    NIcon,
    NDropdown,
    NButton,
    NAvatar,
    NDrawer,
    NDrawerContent,
    type MenuOption,
} from "naive-ui";
import { computed, h, onMounted, ref, watch, type Component } from "vue";
import { RouterView, useRoute, useRouter } from "vue-router";
import {
    LogOutOutline,
    HomeOutline,
    PersonCircleOutline,
    MenuOutline,
    ChevronDownOutline,
    CloseOutline,
} from "@vicons/ionicons5";
import { AuthenticationApi } from "api-doc";
import { adminMenuGroups } from "@/parts/layout/menu";
import { useAuthStore } from "@/stores/auth";
import { useIsMobile } from "@/composables/use-mobile";

const route = useRoute();
const router = useRouter();
const authStore = useAuthStore();

const collapsed = ref(false);
const isMobile = useIsMobile();
const mobileMenuOpen = ref(false);

function renderIcon(icon: Component) {
    return () => h(NIcon, null, { default: () => h(icon) });
}

const menuOptions = computed<MenuOption[]>(() =>
    adminMenuGroups.map((group) => ({
        type: "group" as const,
        label: group.label,
        key: `group-${group.key}`,
        children: group.children.map((item) => ({
            label: item.mock ? `${item.label} · mock` : item.label,
            key: item.path,
            icon: item.icon ? renderIcon(item.icon) : undefined,
        })),
    })),
);

const activeKey = computed(() => {
    const paths = adminMenuGroups
        .flatMap(group => group.children)
        .map(item => item.path)
        .filter(path => path !== "/")
        .sort((left, right) => right.length - left.length);
    return paths.find(path => route.path === path || route.path.startsWith(`${path}/`)) ?? route.path;
});

const pageTitle = computed(() => {
    const matched = route.matched[route.matched.length - 1];
    return (matched?.meta?.title as string) || "管理后台";
});

const userDropdownOptions = [
    { label: "返回官网", key: "home", icon: renderIcon(HomeOutline) },
    { type: "divider" as const, key: "divider-1" },
    { label: "退出登录", key: "logout", icon: renderIcon(LogOutOutline) },
];

function handleMenuSelect(key: string) {
    mobileMenuOpen.value = false;
    router.push(key);
}

function toggleNavigation() {
    if (isMobile.value) {
        mobileMenuOpen.value = true;
        return;
    }
    collapsed.value = !collapsed.value;
}

async function loadProfile() {
    if (!authStore.isLoggedIn() || authStore.getProfile()) return;
    try {
        const info = await AuthenticationApi.getUserInfo();
        authStore.setProfile({
            userId: info.userId,
            userName: info.userName,
            roles: info.roles ?? [],
        });
    } catch {
        // 401 已由拦截器统一处理
    }
}

function handleUserAction(key: string) {
    if (key === "logout") {
        authStore.clearToken();
        window.$message?.success("已退出登录");
        router.push("/login");
    } else if (key === "home") {
        const webBaseUrl = (import.meta.env.VITE_WEB_BASE_URL || "https://www.example.com").replace(/\/+$/, "");
        window.location.href = webBaseUrl;
    }
}

onMounted(() => {
    void loadProfile();
});

watch(() => route.fullPath, () => {
    mobileMenuOpen.value = false;
});

watch(isMobile, (mobile) => {
    if (!mobile) mobileMenuOpen.value = false;
});
</script>

<template>
    <div class="admin-layout flex h-[100dvh] min-w-0 overflow-hidden bg-[#f5f6f8]">
        <NLayout has-sider class="flex-1 min-w-0">
            <NLayoutSider
                v-if="!isMobile && !collapsed"
                bordered
                :collapsed="collapsed"
                :collapsed-width="56"
                :width="228"
                show-trigger="bar"
                @update:collapsed="collapsed = $event"
            >
                <div class="flex h-14 items-center gap-2 overflow-hidden border-b border-[#eef0f3] px-4 whitespace-nowrap">
                    <span class="inline-flex h-7 w-7 shrink-0 items-center justify-center rounded-lg bg-[#5b7fff] text-sm font-bold text-white">
                        R
                    </span>
                    <span v-if="!collapsed" class="truncate text-[15px] font-semibold text-[#1f2430]">
                        Rust Web Template
                    </span>
                </div>
                <NMenu
                    :collapsed="collapsed"
                    :collapsed-width="56"
                    :collapsed-icon-size="20"
                    :options="menuOptions"
                    :value="activeKey"
                    @update:value="handleMenuSelect"
                />
            </NLayoutSider>

            <NLayout>
                <NLayoutHeader bordered class="!h-14">
                    <div class="flex h-14 min-w-0 items-center justify-between gap-2 px-3 sm:px-4">
                        <div class="flex min-w-0 items-center gap-2">
                            <NButton text aria-label="打开导航菜单" @click="toggleNavigation">
                                <template #icon>
                                    <NIcon size="20"><MenuOutline /></NIcon>
                                </template>
                            </NButton>
                            <span class="truncate text-[15px] font-medium text-[#1f2430]">{{ pageTitle }}</span>
                        </div>
                        <NDropdown :options="userDropdownOptions" trigger="click" @select="handleUserAction">
                            <div class="flex max-w-[min(220px,45vw)] cursor-pointer items-center gap-2 rounded-md px-1 py-1 hover:bg-[#f0f2f5] sm:px-2">
                                <NAvatar round size="small" class="!bg-[#5b7fff]">
                                    <PersonCircleOutline />
                                </NAvatar>
                                <div class="hidden min-w-0 text-left leading-tight sm:block">
                                    <div class="max-w-[160px] truncate text-[13px] font-medium text-[#1f2430]">
                                        {{ authStore.profile?.userName || "管理员" }}
                                    </div>
                                    <div class="max-w-[160px] truncate text-xs text-[#8a8f99]">
                                        {{ authStore.profile?.roles?.join(", ") || "加载中…" }}
                                    </div>
                                </div>
                                <NIcon size="14" class="text-[#8a8f99]"><ChevronDownOutline /></NIcon>
                            </div>
                        </NDropdown>
                    </div>
                </NLayoutHeader>
                <NLayoutContent>
                    <div class="admin-content min-h-[calc(100dvh-56px)] w-full min-w-0 p-2.5 sm:p-4 lg:p-6">
                        <RouterView v-slot="{ Component }">
                            <component :is="Component" />
                        </RouterView>
                    </div>
                </NLayoutContent>
            </NLayout>
        </NLayout>

        <NDrawer v-model:show="mobileMenuOpen" placement="left" :width="300" class="mobile-admin-drawer">
            <NDrawerContent body-content-style="padding: 0; display: flex; flex-direction: column; min-height: 0; height: 100%;">
                <div class="flex h-14 items-center gap-2 border-b border-[#eef0f3] px-4">
                    <span class="inline-flex h-7 w-7 shrink-0 items-center justify-center rounded-lg bg-[#5b7fff] text-sm font-bold text-white">
                        R
                    </span>
                    <span class="truncate text-[15px] font-semibold text-[#1f2430]">Rust Web Template</span>
                    <NButton text class="ml-auto" aria-label="关闭导航菜单" @click="mobileMenuOpen = false">
                        <template #icon>
                            <NIcon size="20"><CloseOutline /></NIcon>
                        </template>
                    </NButton>
                </div>
                <div class="min-h-0 flex-1 overflow-y-auto overscroll-contain">
                    <NMenu
                        :options="menuOptions"
                        :value="activeKey"
                        @update:value="handleMenuSelect"
                    />
                </div>
            </NDrawerContent>
        </NDrawer>
    </div>
</template>
