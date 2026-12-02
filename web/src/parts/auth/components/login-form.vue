<script setup lang="ts">
import { computed, ref, toRef } from "vue";
import { useRoute } from "vue-router";
import { AppAuthApi } from "api-doc";
import { useSendCode } from "../hooks/use-send-code";
import { showToast } from "vant";
import router from "@/router";
import { useAuthStore } from "@/stores/auth";
import { useProfileStore } from "@/parts/profile/stores/profile";
import { BTN_PRIMARY_CLASS } from "@/utils/ui";
import { AUTH_RESET_PASSWORD_PATH, safeAuthRedirect } from "@/utils/auth-redirect";

const emit = defineEmits<{
    (e: "switch-to-register"): void;
}>();

const authStore = useAuthStore();
const profileStore = useProfileStore();
const route = useRoute();
const redirectPath = computed(() => safeAuthRedirect(route.query.redirect));

const formValue = ref<AppAuthApi.AppLoginRequest>(init());

const { canSendCode, sendCodeText, sendCode, sending } = useSendCode(
    toRef(formValue.value, "identifier"),
    AppAuthApi.ApiVerificationPurpose.Login,
);

function init(): AppAuthApi.AppLoginRequest {
    return {
        identifier: "",
        password: "",
        verificationCode: "",
    };
}

const rememberMe = ref(true);
const showPassword = ref(false);
const submitting = ref(false);

const togglePasswordVisibility = () => {
    showPassword.value = !showPassword.value;
};

const verifyForm = () => {
    if (!formValue.value.identifier) {
        showToast("请输入邮箱地址");
        return false;
    }
    const identifier = formValue.value.identifier.trim();
    if (!/\S+@\S+\.\S+/.test(identifier)) {
        showToast("请输入有效的邮箱地址");
        return false;
    }
    formValue.value.identifier = identifier;
    if (!formValue.value.password) {
        showToast("请输入密码");
        return false;
    }
    if (!formValue.value.verificationCode) {
        showToast("请输入验证码");
        return false;
    }
    return true;
};

const handleLogin = async() => {
    if (!verifyForm()) {
        return;
    }
    submitting.value = true;
    try {
        const { token, refreshToken } = await AppAuthApi.login(formValue.value);
        authStore.setTokens(token, refreshToken);
        // 登录后立即按新账号刷新侧栏资料；与侧栏挂载时的请求共用 inflight。
        void profileStore.fetchProfile();
        showToast("登录成功");
        await router.replace(redirectPath.value ?? "/dashboard");
    } catch {
        // 错误已由拦截器统一处理并显示
    } finally {
        submitting.value = false;
    }
};

const goToRegister = () => {
    emit("switch-to-register");
};

const goToResetPassword = () => {
    router.push({
        path: AUTH_RESET_PASSWORD_PATH,
        query: redirectPath.value ? { redirect: redirectPath.value } : {},
    });
};
</script>

<template>
    <div>
        <!-- 邮箱输入 -->
        <div class="mb-3">
            <label class="mb-1.5 block text-left text-[12px] font-semibold text-[#344054]">邮箱</label>
            <van-field v-model="formValue.identifier" type="email" placeholder="请输入邮箱地址" autocomplete="email" class="field-box">
                <template #left-icon>
                    <van-icon name="contact-o" class="text-[#98A2B3] mr-2" />
                </template>
            </van-field>
        </div>

        <!-- 密码输入 -->
        <div class="mb-3">
            <label class="mb-1.5 block text-left text-[12px] font-semibold text-[#344054]">密码</label>
            <van-field v-model="formValue.password" :type="showPassword ? 'text' : 'password'" placeholder="输入您的密码" autocomplete="current-password" class="field-box">
                <template #left-icon>
                    <van-icon name="lock" class="text-[#98A2B3] mr-2" />
                </template>
                <template #right-icon>
                    <van-icon :name="showPassword ? 'eye-o' : 'closed-eye'" class="text-[#98A2B3] cursor-pointer" @click="togglePasswordVisibility" />
                </template>
            </van-field>
        </div>

        <!-- 验证码输入 -->
        <div class="mb-3">
            <label class="mb-1.5 block text-left text-[12px] font-semibold text-[#344054]">验证码</label>
            <van-field v-model="formValue.verificationCode" type="text" placeholder="请输入验证码" class="field-box"
                       autocomplete="one-time-code">
                <template #left-icon>
                    <van-icon name="shield-o" class="text-[#98A2B3] mr-2" />
                </template>
                <template #button>
                    <button type="button" class="text-sm font-medium transition-colors"
                            :class="canSendCode ? 'text-[#111827]! hover:opacity-70' : 'text-[#98A2B3] cursor-not-allowed'"
                            :disabled="!canSendCode" @click="sendCode">
                        <van-loading v-if="sending" class="inline-block align-middle" size="14px" />
                        {{ sending ? "发送中" : sendCodeText }}
                    </button>
                </template>
            </van-field>
        </div>

        <!-- 记住我和忘记密码 -->
        <div class="mb-4 flex items-center justify-between">
            <van-checkbox v-model="rememberMe" icon-size="16px" class="text-[12px]" shape="square">记住我</van-checkbox>
            <a href="#" class="text-[12px] font-medium text-[#667085] hover:text-[#111827]" @click.prevent="goToResetPassword">忘记密码？</a>
        </div>

        <!-- 登录按钮 -->
        <van-button type="primary" block size="large" :class="[BTN_PRIMARY_CLASS, 'mb-3 !h-11 !min-h-11']" :loading="submitting"
                    loading-text="登录中..." @click="handleLogin">
            立即登录
        </van-button>

        <!-- 底部注册链接 -->
        <div class="border-t border-[#EEF2F7] pt-3 text-center text-[12px] text-[#98A2B3]">
            <span>还没有账号？</span>
            <a href="#" class="ml-1 font-semibold text-[#111827] hover:text-[#3B82F6]" @click.prevent="goToRegister">立即免费注册</a>
        </div>
    </div>
</template>
