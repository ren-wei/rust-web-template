<script setup lang="ts">
import { useMessage, useDialog } from "naive-ui";
import { RouterView } from "vue-router";
import { onUnmounted } from "vue";

// 在 Provider 内注册全局反馈 API，供拦截器与各页面直接调用
const message = useMessage();
const dialog = useDialog();
window.$message = message;
window.$dialog = dialog;
onUnmounted(() => {
    window.$message = undefined;
    window.$dialog = undefined;
});
</script>

<template>
    <div class="app-layout flex min-h-[100dvh] flex-col">
        <main class="app-main flex-1">
            <RouterView />
        </main>
    </div>
</template>
