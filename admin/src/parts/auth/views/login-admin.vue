<script setup lang="ts">
import { NButton, NInput, NForm, NFormItem } from "naive-ui";
import { ref } from "vue";
import { useRoute, useRouter } from "vue-router";
import { AuthenticationApi } from "api-doc";
import { useAuthStore } from "@/stores/auth";

const route = useRoute();
const router = useRouter();
const authStore = useAuthStore();

const identifier = ref("");
const password = ref("");
const loading = ref(false);

const canSubmit = () => identifier.value.trim() && password.value;

const goHome = () => {
    const webBaseUrl = (import.meta.env.VITE_WEB_BASE_URL || "https://www.example.com").replace(/\/+$/, "");
    window.location.href = webBaseUrl;
};

async function handleLogin() {
    if (!canSubmit()) {
        window.$message?.warning("请输入账号和密码");
        return;
    }
    loading.value = true;
    try {
        const result = await AuthenticationApi.login({
            identifier: identifier.value.trim(),
            password: password.value,
        });
        authStore.setTokens(result.token, result.refresh_token);
        try {
            const info = await AuthenticationApi.getUserInfo();
            authStore.setProfile({
                userId: info.userId,
                userName: info.userName,
                roles: info.roles ?? [],
            });
        } catch {
            // 用户信息失败不阻塞进入后台
        }
        window.$message?.success("登录成功");
        const redirect = route.query.redirect as string | undefined;
        const target = redirect && redirect.startsWith("/") && redirect !== "/login" ? redirect : "/";
        const resolved = router.resolve(target);
        const validTarget = resolved.matched.some(record => record.meta.requiresAuth === true);
        router.push(validTarget ? target : "/");
    } catch {
        // 错误提示已由拦截器统一处理
    } finally {
        loading.value = false;
    }
}
</script>

<style scoped>
/* 占位文案在输入框内垂直居中（部分环境下 Naive UI 单行输入框默认会贴顶） */
:deep(.n-input__placeholder) {
    display: flex;
    align-items: center;
}
</style>

<template>
    <div class="flex min-h-[100dvh] items-center justify-center bg-[#f0f2f5] px-4">
        <div class="w-full max-w-[960px] overflow-hidden rounded-2xl bg-white shadow-xl">
            <div class="flex min-h-[480px] sm:min-h-[520px]">
                <div class="hidden flex-1 flex-col justify-between bg-[#5b7fff] p-10 text-white md:flex">
                    <div class="flex items-center gap-2">
                        <span class="inline-flex h-9 w-9 items-center justify-center rounded-xl bg-white/20 text-lg font-bold">
                            R
                        </span>
                        <span class="text-xl font-semibold">Rust Web Template 管理后台</span>
                    </div>
                    <div>
                        <h1 class="mb-3 text-3xl font-semibold">集中治理 · 审计可溯</h1>
                        <p class="mb-6 text-[15px] leading-relaxed text-white/80">
                            面向运营与管理员提供 RBAC 权限治理、系统配置与操作审计能力。
                        </p>
                        <ul class="space-y-2 text-sm text-white/90">
                            <li>· 域名 / 组织 / 角色 / 菜单 / 接口权限收敛</li>
                            <li>· 用户、AccessKey、定时任务等数据运营</li>
                            <li>· 登录与操作日志完整审计追溯</li>
                        </ul>
                    </div>
                </div>
                <div class="flex flex-1 flex-col justify-center bg-white p-5 sm:p-10">
                    <h2 class="mb-1 text-xl font-semibold text-[#1f2430]">管理员登录</h2>
                    <p class="mb-8 text-sm text-[#8a8f99]">
                        后台账号由平台管理员开通，无公开注册入口
                    </p>
                    <NForm size="large" @keyup.enter="handleLogin">
                        <NFormItem label="账号">
                            <NInput v-model:value="identifier" placeholder="用户名" />
                        </NFormItem>
                        <NFormItem label="密码">
                            <NInput
                                v-model:value="password"
                                type="password"
                                show-password-on="click"
                                placeholder="请输入密码"
                            />
                        </NFormItem>
                        <NButton
                            type="primary"
                            size="large"
                            block
                            :loading="loading"
                            :disabled="!canSubmit()"
                            @click="handleLogin"
                        >
                            登 录
                        </NButton>
                    </NForm>
                    <div class="mt-8 text-center">
                        <NButton text type="primary" @click="goHome">← 返回官网首页</NButton>
                    </div>
                </div>
            </div>
        </div>
    </div>
</template>
