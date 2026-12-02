<script setup lang="ts">
import { NButton, NResult } from "naive-ui";
import { useRouter } from "vue-router";
import { useAuthStore } from "@/stores/auth";

const router = useRouter();
const authStore = useAuthStore();
</script>

<template>
    <NResult status="404" title="404" description="页面不存在或没有访问权限">
        <template #footer>
            <NButton type="primary" @click="router.push(authStore.isAdminSession() ? '/' : '/login')">
                {{ authStore.isAdminSession() ? "返回概览看板" : "返回登录" }}
            </NButton>
        </template>
    </NResult>
</template>
