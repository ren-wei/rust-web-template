<template>
    <div class="flex min-h-screen flex-col items-center justify-center px-4">
        <div class="-mt-10 text-center">
            <h1 class="mb-4 text-9xl font-bold text-[#E5E7EB]">404</h1>
            <p class="mb-2 text-[16px] font-semibold text-[#111827]">页面不存在</p>
            <p class="mb-8 text-[12px] text-[#98A2B3]">抱歉，您访问的页面不存在或已被移除</p>
            <button :class="BTN_PRIMARY_INLINE_CLASS" type="button" @click="goHome">返回首页</button>
        </div>
    </div>
</template>

<script setup lang="ts">
import { useRouter } from "vue-router";
import { BTN_PRIMARY_INLINE_CLASS } from "@/utils/ui";

const router = useRouter();

const goHome = () => {
    router.push("/");
};
</script>
