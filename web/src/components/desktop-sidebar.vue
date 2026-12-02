<script setup lang="ts">
import { computed, onMounted } from "vue";
import { useRoute } from "vue-router";
import { useProfileStore } from "@/parts/profile/stores/profile";

const route = useRoute();
const profileStore = useProfileStore();

const navItems = [
    { label: "工作台", path: "/dashboard", icon: "wap-home-o" },
    { label: "我的", path: "/profile", icon: "user-o" },
];

const isActive = (path: string) => {
    if (path === "/dashboard") return route.path === "/dashboard";
    return route.path.startsWith(path);
};

const displayName = computed(() => profileStore.displayName || "未设置用户名");
const contact = computed(() => profileStore.contact || "未绑定联系方式");

onMounted(() => {
    if (!profileStore.isLoaded) {
        void profileStore.fetchProfile();
    }
});
</script>

<template>
    <aside class="relative z-20 hidden h-full w-[72px] shrink-0 flex-col border-r border-[#EEF2F7] bg-white/90 px-2 pb-4 pt-5 backdrop-blur-xl lg:flex min-[1100px]:w-[232px] min-[1100px]:px-3.5">
        <router-link to="/dashboard" class="flex items-center justify-center gap-2.5 px-2 text-left min-[1100px]:justify-start">
            <img src="/favicon.svg" alt="" class="h-[34px] w-[34px] shrink-0" aria-hidden="true" />
            <span class="hidden min-w-0 min-[1100px]:block">
                <span class="block text-[14px] font-bold tracking-[-0.02em] text-[#111827]">Rust Web Template</span>
                <span class="mt-0.5 block text-[10px] text-[#98A2B3]">全栈业务模板</span>
            </span>
        </router-link>

        <div class="hidden px-2.5 pb-2 pt-5 text-[10px] font-bold tracking-[0.12em] text-[#A5ADBA] min-[1100px]:block">工作空间</div>
        <nav class="flex flex-col gap-1">
            <router-link
                v-for="item in navItems"
                :key="item.path"
                :to="item.path"
                class="flex h-11 cursor-pointer items-center justify-center gap-0 rounded-xl px-0 text-left transition-colors min-[1100px]:justify-start min-[1100px]:gap-3 min-[1100px]:px-3"
                :class="isActive(item.path)
                    ? 'bg-[#EFF6FF] text-[#3B82F6]'
                    : 'text-[#667085] hover:bg-[#F5F7FA] hover:text-[#111827]'"
            >
                <van-icon :name="item.icon" size="19px" />
                <span class="hidden flex-1 text-[12px] font-semibold min-[1100px]:block">{{ item.label }}</span>
            </router-link>
        </nav>

        <div class="flex-1" />

        <router-link
            to="/profile"
            class="flex items-center justify-center gap-2.5 rounded-xl px-2 py-2 text-left transition-colors hover:bg-[#F7F8FA] min-[1100px]:justify-start"
        >
            <span class="flex h-9 w-9 shrink-0 items-center justify-center overflow-hidden rounded-full bg-[#EFF6FF] text-[12px] font-semibold text-[#3B82F6]">
                <img
                    v-if="profileStore.userInfo?.avatar"
                    :src="profileStore.userInfo.avatar"
                    :alt="displayName"
                    class="h-full w-full object-cover"
                >
                <span v-else>{{ profileStore.avatarText || "?" }}</span>
            </span>
            <span class="hidden min-w-0 flex-1 min-[1100px]:block">
                <span class="block truncate text-[12px] font-semibold text-[#111827]">{{ displayName }}</span>
                <span class="mt-0.5 block truncate text-[10px] text-[#98A2B3]">{{ contact }}</span>
            </span>
        </router-link>
    </aside>
</template>
