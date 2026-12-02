<script setup lang="ts">
import { onMounted, ref } from "vue";
import { useRouter } from "vue-router";
import { AppAuthApi } from "api-doc";
import { useAuthStore } from "@/stores/auth";
import { AUTH_LOGIN_PATH } from "@/utils/auth-redirect";

const router = useRouter();
const authStore = useAuthStore();

/** 已登录时右上角展示的账号名 */
const userName = ref("");

const loadUserName = async() => {
    if (!authStore.getToken()) {
        userName.value = "";
        return;
    }
    try {
        const info = await AppAuthApi.getUserInfo();
        userName.value = info.username || info.email;
    } catch {
        // 令牌过期或非前台用户令牌：回落到未登录展示，不打扰用户
        userName.value = "";
    }
};

onMounted(loadUserName);

const handleLogout = async() => {
    try {
        await AppAuthApi.logout();
    } catch {
        // 退出接口失败也要清掉本地登录态
    }
    authStore.clearToken();
    userName.value = "";
    window.$message?.success("已退出登录");
};

const goLogin = () => {
    router.push(AUTH_LOGIN_PATH);
};

const goRegister = () => {
    router.push({ path: AUTH_LOGIN_PATH, query: { tab: "register" }});
};
</script>

<template>
    <header class="navbar fixed top-0 left-0 right-0 h-16 bg-white border-b border-gray-100 z-50">
        <div class="navbar-content mx-auto flex h-full max-w-[1200px] items-center justify-between gap-3 px-4 sm:px-6">
            <div class="navbar-left">
                <span class="navbar-logo cursor-pointer whitespace-nowrap text-base font-bold text-gray-900 sm:text-xl" @click="router.push('/')">
                    Rust Web Template
                </span>
            </div>
            <div class="navbar-center hidden gap-8 sm:flex">
                <router-link to="/#features" class="navbar-link text-gray-600 no-underline text-sm hover:text-gray-900">
                    功能介绍
                </router-link>
                <router-link to="/#workflow" class="navbar-link text-gray-600 no-underline text-sm hover:text-gray-900">
                    使用流程
                </router-link>
            </div>
            <div class="navbar-right flex shrink-0 items-center gap-1 sm:gap-3">
                <template v-if="userName">
                    <button class="navbar-user max-w-[96px] truncate text-sm text-gray-600 sm:max-w-[180px]" type="button" @click="router.push('/dashboard')">
                        {{ userName }}
                    </button>
                    <button class="navbar-action" type="button" @click="handleLogout">退出</button>
                </template>
                <template v-else>
                    <button class="navbar-action" type="button" @click="goLogin">登录</button>
                    <button class="navbar-primary" type="button" @click="goRegister">免费注册</button>
                </template>
            </div>
        </div>
    </header>
</template>

<style scoped>
.navbar-action {
    padding: 8px 10px;
    color: #4b5563;
    font-size: 14px;
}

.navbar-action:hover {
    color: #111827;
}

.navbar-primary {
    border-radius: 8px;
    background: #5b7fff;
    padding: 8px 16px;
    color: #fff;
    font-size: 14px;
    font-weight: 500;
}

.navbar-primary:hover {
    background: #7b95ff;
}
</style>
