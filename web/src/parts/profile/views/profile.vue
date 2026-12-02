<script setup lang="ts">
import { computed, onMounted, ref } from "vue";
import { useRouter } from "vue-router";
import { showConfirmDialog } from "vant";
import { useTopNavStore } from "@/stores/top-nav";
import { useProfileStore } from "@/parts/profile/stores/profile";
import UserCard from "@/parts/profile/components/user-card.vue";
import MenuRow from "@/parts/profile/components/menu-row.vue";
import InstallGuide from "@/parts/profile/components/install-guide.vue";
import DesktopPageHeader from "@/components/desktop-page-header.vue";
import { isIOSPlatform, isStandaloneMode, requestInstall } from "@/utils/pwa";

const APP_VERSION = __APP_VERSION__;
const router = useRouter();
const topNavStore = useTopNavStore();
const profileStore = useProfileStore();

/** 「安装到主屏幕」只在未安装的浏览器里出现；iOS 弹手动引导，其他平台走系统安装弹窗 */
const showInstallGuide = ref(false);
const showInstallEntry = computed(() => !isStandaloneMode());

const handleInstallClick = async () => {
    if (isIOSPlatform()) {
        showInstallGuide.value = true;
        return;
    }
    const outcome = await requestInstall();
    if (outcome === "accepted") {
        window.$message?.success("已添加到主屏幕");
    } else if (outcome === "unavailable") {
        // 事件还没派发或浏览器不支持：退回菜单手动安装提示
        window.$message?.info("请在浏览器菜单中选择「安装应用」");
    }
};

const handleLogout = async () => {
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

const desktopMenuItems = computed(() => [
    { key: "profile", icon: "edit", tone: "blue", title: "编辑资料", desc: "修改用户名显示名" },
    { key: "security", icon: "shield-o", tone: "green", title: "账号安全", desc: profileStore.lastLoginText || "登录与账号设置" },
    ...(showInstallEntry.value
        ? [{ key: "install", icon: "wap-home-o", tone: "green", title: "安装到主屏幕", desc: "像 App 一样使用" }]
        : []),
    { key: "logout", icon: "revoke", tone: "amber", title: "退出登录", desc: "清除本机登录态" },
]);

const openDesktopMenu = (key: string) => {
    if (key === "profile") router.push("/profile/edit");
    if (key === "security") router.push("/profile/account-security");
    if (key === "install") void handleInstallClick();
    if (key === "logout") void handleLogout();
};

onMounted(() => {
    topNavStore.setTitle("我的");
    // 底部 tabbar 已承担导航，左上角不放返回
    topNavStore.clearLeft();
    topNavStore.clearRight();

    void profileStore.fetchProfile();
});

/** 首屏加载且还没有数据时显示骨架 */
const showSkeleton = () => profileStore.isLoading && !profileStore.isLoaded;
</script>

<template>
    <div class="min-h-full px-4 pb-28 pt-4 lg:px-7 lg:pb-8 lg:pt-6">
        <DesktopPageHeader
            eyebrow="Account"
            title="个人中心"
            description="管理账号资料与安全设置，查看账号的基本信息。"
        >
            <span
                class="inline-flex h-7 items-center rounded-full px-2.5 text-[11px] font-semibold"
                :class="profileStore.isBanned ? 'bg-[#FFF8EB] text-[#B45309]' : 'bg-[#ECFDF5] text-[#0F7A3D]'"
            >
                {{ profileStore.isBanned ? "账号已禁用" : "账号正常" }}
            </span>
            <span class="inline-flex h-7 items-center rounded-full bg-[#F1F3F6] px-2.5 text-[11px] font-semibold text-[#667085]">
                v{{ APP_VERSION }}
            </span>
        </DesktopPageHeader>

        <div
            v-if="profileStore.isBanned"
            class="mb-3 flex items-center gap-2.5 rounded-[20px] border border-[#FDE7BF] bg-[#FFF8EB] px-3.5 py-3"
        >
            <van-icon name="warning-o" size="18px" class="shrink-0 text-[#F59E0B]" />
            <span class="flex-1 text-[12px] leading-5 text-[#B45309]">账号已被禁用，请联系管理员后再继续使用</span>
        </div>

        <template v-if="showSkeleton()">
            <div class="h-[68px] animate-pulse rounded-[20px] bg-white/70"></div>
            <div class="mt-2.5 h-[54px] animate-pulse rounded-[20px] bg-white/70"></div>
        </template>

        <template v-else>
            <div class="lg:grid lg:grid-cols-[minmax(0,1fr)_330px] lg:items-start lg:gap-[18px]">
                <div class="min-w-0 lg:flex lg:flex-col lg:gap-3.5">
                    <UserCard
                        :name="profileStore.displayName"
                        :avatar="profileStore.userInfo?.avatar"
                        :avatar-text="profileStore.avatarText"
                        :contact="profileStore.contact"
                        :banned="profileStore.isBanned"
                        @open="router.push('/profile/edit')"
                    />

                    <!-- 功能列表 -->
                    <div class="mt-2.5 overflow-hidden rounded-[20px] bg-white shadow-[0_8px_30px_rgba(15,23,42,0.04)] lg:hidden">
                        <MenuRow icon="edit" title="编辑资料" hint="修改用户名显示名" @click="router.push('/profile/edit')" />
                        <MenuRow
                            icon="shield-o"
                            title="账号安全"
                            tone="green"
                            :hint="profileStore.lastLoginText"
                            @click="router.push('/profile/account-security')"
                        />
                        <MenuRow
                            v-if="showInstallEntry"
                            icon="wap-home-o"
                            title="安装到主屏幕"
                            tone="green"
                            hint="像 App 一样使用"
                            @click="handleInstallClick"
                        />
                        <MenuRow icon="revoke" title="退出登录" tone="amber" @click="handleLogout" />
                    </div>

                    <section class="mt-3 hidden rounded-[20px] bg-white p-4 shadow-[0_8px_30px_rgba(15,23,42,0.04)] lg:block lg:mt-0">
                        <div class="flex items-end justify-between gap-3">
                            <div>
                                <h2 class="text-[14px] font-semibold text-[#111827]">常用功能</h2>
                                <p class="mt-1 text-[11px] text-[#98A2B3]">账号资料与安全相关的快捷入口</p>
                            </div>
                        </div>
                        <div class="mt-3 grid grid-cols-2 gap-2.5">
                            <button
                                v-for="item in desktopMenuItems"
                                :key="item.key"
                                type="button"
                                class="flex items-center gap-3 rounded-[14px] border border-[#EEF2F7] bg-[#FAFBFC] p-3 text-left transition-colors hover:border-[#DCE7F8] hover:bg-[#F7FAFF]"
                                @click="openDesktopMenu(item.key)"
                            >
                                <span
                                    class="flex h-9 w-9 shrink-0 items-center justify-center rounded-xl"
                                    :class="{
                                        'bg-[#F5F3FF] text-[#7C3AED]': item.tone === 'violet',
                                        'bg-[#ECFDF5] text-[#16A34A]': item.tone === 'green',
                                        'bg-[#FFF8EB] text-[#F59E0B]': item.tone === 'amber',
                                        'bg-[#EFF6FF] text-[#3B82F6]': item.tone === 'blue',
                                    }"
                                >
                                    <van-icon :name="item.icon" size="18px" />
                                </span>
                                <span class="min-w-0 flex-1">
                                    <span class="block text-[12px] font-semibold text-[#111827]">{{ item.title }}</span>
                                    <span class="mt-0.5 block truncate text-[10px] text-[#98A2B3]">{{ item.desc }}</span>
                                </span>
                                <van-icon name="arrow" size="13px" class="shrink-0 text-[#C7CCD6]" />
                            </button>
                        </div>
                    </section>

                    <p class="mt-4 text-center text-[12px] text-[#98A2B3] lg:hidden">rust-web-template v{{ APP_VERSION }}</p>
                </div>

                <aside class="mt-3 hidden min-w-0 flex-col gap-3.5 lg:mt-0 lg:flex">
                    <section class="rounded-[18px] border border-[#EEF2F7] bg-white p-4 shadow-[0_8px_30px_rgba(15,23,42,0.04)]">
                        <div class="flex items-center justify-between gap-3">
                            <h2 class="text-[14px] font-semibold text-[#111827]">账户信息</h2>
                            <span class="rounded-full bg-[#ECFDF5] px-2 py-0.5 text-[10px] font-semibold text-[#0F7A3D]">已登录</span>
                        </div>
                        <div class="mt-2.5 divide-y divide-[#EEF2F7] text-[11px]">
                            <div class="flex items-center justify-between gap-4 py-2.5">
                                <span class="text-[#98A2B3]">邮箱</span>
                                <b class="max-w-[190px] truncate font-medium text-[#667085]">{{ profileStore.userInfo?.email || "-" }}</b>
                            </div>
                            <div class="flex items-center justify-between gap-4 py-2.5">
                                <span class="text-[#98A2B3]">手机号</span>
                                <b class="max-w-[190px] truncate font-medium text-[#667085]">{{ profileStore.userInfo?.phoneNumber || "-" }}</b>
                            </div>
                            <div class="flex items-center justify-between gap-4 py-2.5">
                                <span class="text-[#98A2B3]">账号状态</span>
                                <b :class="profileStore.isBanned ? 'text-[#B45309]' : 'text-[#0F7A3D]'">{{ profileStore.isBanned ? "已禁用" : "正常" }}</b>
                            </div>
                            <div class="flex items-center justify-between gap-4 py-2.5">
                                <span class="text-[#98A2B3]">最近登录</span>
                                <b class="font-medium text-[#667085]">{{ profileStore.lastLoginText || "-" }}</b>
                            </div>
                            <div class="flex items-center justify-between gap-4 py-2.5">
                                <span class="text-[#98A2B3]">用户 ID</span>
                                <b class="font-medium text-[#667085]">{{ profileStore.userInfo?.userId ?? "-" }}</b>
                            </div>
                        </div>
                    </section>

                    <p class="text-center text-[10px] text-[#98A2B3]">rust-web-template v{{ APP_VERSION }}</p>
                </aside>
            </div>
        </template>

        <InstallGuide v-if="showInstallGuide" @close="showInstallGuide = false" />
    </div>
</template>
