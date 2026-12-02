<script setup lang="ts">
import { useRoute, useRouter } from "vue-router";

const route = useRoute();
const router = useRouter();

const navItems = [
    { name: "首页", path: "/dashboard", icon: "home-o" },
    { name: "我的", path: "/profile", icon: "user-o" },
];

const isActive = (path: string) => {
    if (path === "/dashboard") {
        return route.path === "/dashboard";
    }
    return route.path.startsWith(path);
};

const onNavClick = (path: string) => {
    router.push(path);
};
</script>

<template>
    <div class="absolute bottom-[calc(1rem+env(safe-area-inset-bottom))] left-4 right-4 z-100 h-[52px] rounded-full bg-white shadow-[0_10px_30px_rgba(15,23,42,0.12)]">
        <div class="flex h-full items-center px-1">
            <div
                v-for="item in navItems"
                :key="item.path"
                class="tap mx-1.5 flex h-11 w-0 flex-1 cursor-pointer flex-col items-center justify-center gap-0.5 rounded-full text-[11px] transition-[background-color,color,box-shadow] duration-200"
                :class="isActive(item.path)
                    ? 'bg-[#3B82F6] text-white shadow-[0_8px_18px_rgba(59,130,246,0.35)]'
                    : 'bg-transparent text-[#98A2B3] shadow-none'"
                @click="onNavClick(item.path)"
            >
                <van-icon :name="item.icon" class="text-[20px]" />
                <span class="leading-none">{{ item.name }}</span>
            </div>
        </div>
    </div>
</template>
