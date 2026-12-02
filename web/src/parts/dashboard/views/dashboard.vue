<script setup lang="ts">
import { computed, onMounted } from "vue";
import { useRouter } from "vue-router";
import { useTopNavStore } from "@/stores/top-nav";
import { useProfileStore } from "@/parts/profile/stores/profile";
import DesktopPageHeader from "@/components/desktop-page-header.vue";

const router = useRouter();
const topNavStore = useTopNavStore();
const profileStore = useProfileStore();

const greeting = computed(() => {
    const hour = new Date().getHours();
    const part = hour < 12 ? "上午好" : hour < 18 ? "下午好" : "晚上好";
    return `${part}，${profileStore.displayName || "欢迎回来"}`;
});

/** 工作台上的快捷入口：新增业务模块后把入口加到这里即可 */
const quickActions = [
    { key: "profile", icon: "edit", tone: "blue", title: "个人资料", desc: "修改用户名与头像", path: "/profile/edit" },
    { key: "security", icon: "shield-o", tone: "green", title: "账号安全", desc: "改密与注销申请", path: "/profile/account-security" },
    { key: "account", icon: "user-o", tone: "violet", title: "个人中心", desc: "账号信息与常用设置", path: "/profile" },
];

/** 模板已内置、无需再写的通用能力，供接入业务时对照 */
const builtInCapabilities = [
    { title: "账号体系", desc: "注册 / 登录 / 验证码 / 令牌刷新 / 注销申请" },
    { title: "权限控制", desc: "RBAC 角色、菜单与接口权限，Casbin 策略入库" },
    { title: "系统配置", desc: "配置项集中管理，改完即时下发到运行中的服务" },
    { title: "审计日志", desc: "登录、操作与系统日志三类留痕，可按维度检索" },
    { title: "定时任务", desc: "任务注册与执行记录，支持分布式锁避免重复执行" },
];

onMounted(() => {
    topNavStore.setTitle("工作台");
    // 底部 tabbar 已承担导航，左上角不再放没有实现的菜单按钮
    topNavStore.clearLeft();
    topNavStore.setAvatarMode(() => {
        router.push("/profile");
    });

    void profileStore.fetchProfile();
});

/** 首屏加载且还没有数据时显示骨架 */
const showSkeleton = () => profileStore.isLoading && !profileStore.isLoaded;
</script>

<template>
    <div class="min-h-full px-4 pb-28 pt-4 lg:px-7 lg:pb-8 lg:pt-6">
        <DesktopPageHeader
            eyebrow="Overview"
            :title="greeting"
            description="账号相关的常用操作无需进入二级页面，业务模块接入后在这里加入口即可。"
        >
            <span
                class="inline-flex h-7 items-center rounded-full px-2.5 text-[11px] font-semibold"
                :class="profileStore.isBanned ? 'bg-[#FFF8EB] text-[#B45309]' : 'bg-[#ECFDF5] text-[#0F7A3D]'"
            >
                {{ profileStore.isBanned ? "账号已禁用" : "账号正常" }}
            </span>
        </DesktopPageHeader>

        <div class="flex flex-col lg:grid lg:grid-cols-[minmax(0,1fr)_340px] lg:items-start lg:gap-[18px]">
            <div class="min-w-0 lg:flex lg:flex-col lg:gap-[18px]">
                <!-- 快捷操作 -->
                <section>
                    <h2 class="mb-2.5 px-1 text-[14px] font-semibold text-[#111827]">快捷操作</h2>
                    <div class="grid grid-cols-3 gap-2.5 lg:grid-cols-4">
                        <button
                            v-for="item in quickActions"
                            :key="item.key"
                            type="button"
                            class="flex flex-col items-center gap-2 rounded-[20px] bg-white px-2 py-3.5 text-center shadow-[0_8px_30px_rgba(15,23,42,0.04)] transition active:scale-[0.99] lg:py-4"
                            @click="router.push(item.path)"
                        >
                            <span
                                class="flex h-10 w-10 items-center justify-center rounded-xl lg:h-11 lg:w-11"
                                :class="{
                                    'bg-[#F5F3FF] text-[#7C3AED]': item.tone === 'violet',
                                    'bg-[#ECFDF5] text-[#16A34A]': item.tone === 'green',
                                    'bg-[#FFF8EB] text-[#F59E0B]': item.tone === 'amber',
                                    'bg-[#EFF6FF] text-[#3B82F6]': item.tone === 'blue',
                                }"
                            >
                                <van-icon :name="item.icon" size="19px" />
                            </span>
                            <span class="min-w-0">
                                <span class="block truncate text-[12px] font-semibold text-[#111827]">{{ item.title }}</span>
                                <span class="mt-0.5 hidden truncate text-[10px] text-[#98A2B3] lg:block">{{ item.desc }}</span>
                            </span>
                        </button>
                    </div>
                </section>

                <!-- 内置能力清单 -->
                <section class="mt-6 lg:mt-0">
                    <h2 class="mb-2.5 px-1 text-[14px] font-semibold text-[#111827]">模板内置能力</h2>
                    <div class="overflow-hidden rounded-[20px] bg-white shadow-[0_8px_30px_rgba(15,23,42,0.04)]">
                        <div
                            v-for="item in builtInCapabilities"
                            :key="item.title"
                            class="flex items-start gap-3 border-t border-[#EEF2F7] px-4 py-3 first:border-t-0"
                        >
                            <van-icon name="shield-o" size="17px" class="mt-0.5 shrink-0 text-[#3B82F6]" />
                            <div class="min-w-0">
                                <div class="text-[13px] font-semibold text-[#111827]">{{ item.title }}</div>
                                <div class="mt-0.5 text-[11px] leading-5 text-[#98A2B3]">{{ item.desc }}</div>
                            </div>
                        </div>
                    </div>
                </section>
            </div>

            <aside class="mt-6 hidden min-w-0 flex-col gap-3.5 lg:mt-0 lg:flex">
                <section class="rounded-[18px] border border-[#EEF2F7] bg-white p-4 shadow-[0_8px_30px_rgba(15,23,42,0.04)]">
                    <h2 class="text-[14px] font-semibold text-[#111827]">当前账号</h2>
                    <template v-if="showSkeleton()">
                        <div class="mt-3 h-[18px] animate-pulse rounded-lg bg-[#F1F3F6]"></div>
                        <div class="mt-2 h-[18px] animate-pulse rounded-lg bg-[#F1F3F6]"></div>
                    </template>
                    <div v-else class="mt-2.5 divide-y divide-[#EEF2F7] text-[11px]">
                        <div class="flex items-center justify-between gap-4 py-2.5">
                            <span class="text-[#98A2B3]">显示名</span>
                            <b class="max-w-[190px] truncate font-medium text-[#667085]">{{ profileStore.displayName || "未设置" }}</b>
                        </div>
                        <div class="flex items-center justify-between gap-4 py-2.5">
                            <span class="text-[#98A2B3]">邮箱</span>
                            <b class="max-w-[190px] truncate font-medium text-[#667085]">{{ profileStore.userInfo?.email || "-" }}</b>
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
            </aside>
        </div>
    </div>
</template>
