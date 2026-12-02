<script setup lang="ts">
import { computed, ref } from "vue";
import { useRoute, useRouter } from "vue-router";
import { Icon as VanIcon, Field as VanField, Button as VanButton, showToast } from "vant";
import { AppAuthApi } from "api-doc";
import AuthShell from "@/parts/auth/components/auth-shell.vue";
import { getPasswordStrength } from "../hooks/password-strength";
import { useSendCode } from "../hooks/use-send-code";
import { BTN_PRIMARY_CLASS } from "@/utils/ui";
import { authUrlWithRedirect, safeAuthRedirect } from "@/utils/auth-redirect";

const router = useRouter();
const route = useRoute();
const loginPath = computed(() => authUrlWithRedirect(safeAuthRedirect(route.query.redirect)));

const email = ref("");
const verificationCode = ref("");
const newPassword = ref("");
const confirmPassword = ref("");
const showPassword = ref(false);
const showConfirmPassword = ref(false);
const submitting = ref(false);

// 重置密码的验证码与注册分开计数（用途不同，后端会分别发送）
const { canSendCode, sendCodeText, sendCode, sending } = useSendCode(
    email,
    AppAuthApi.ApiVerificationPurpose.ResetPassword,
);

const passwordStrength = computed(() => getPasswordStrength(newPassword.value));

const verifyForm = () => {
    if (!email.value) {
        showToast("请输入邮箱地址");
        return false;
    }
    if (!/\S+@\S+\.\S+/.test(email.value)) {
        showToast("请输入有效的邮箱地址");
        return false;
    }
    if (!verificationCode.value) {
        showToast("请输入验证码");
        return false;
    }
    if (newPassword.value.length < 6) {
        showToast("密码至少 6 位");
        return false;
    }
    if (newPassword.value !== confirmPassword.value) {
        showToast("两次输入的密码不一致");
        return false;
    }
    return true;
};

const handleSubmit = async() => {
    if (!verifyForm() || submitting.value) {
        return;
    }
    submitting.value = true;
    try {
        await AppAuthApi.resetPassword({
            identifier: email.value,
            newPassword: newPassword.value,
            verificationCode: verificationCode.value,
            verificationType: AppAuthApi.ApiVerificationType.Email,
        });
        showToast("密码已重置，请用新密码登录");
        await router.replace(loginPath.value);
    } catch {
        // 错误已由拦截器统一处理并显示
    } finally {
        submitting.value = false;
    }
};

const goToLogin = () => {
    router.push(loginPath.value);
};
</script>

<template>
    <AuthShell
        title="重置密码"
        description="验证邮箱后设置新密码，重置成功即可回到登录页。"
        back-label="返回登录"
        @back="goToLogin"
    >
        <!-- 邮箱输入 -->
        <div class="mb-3">
            <label class="mb-1.5 block text-left text-[12px] font-semibold text-[#344054]">邮箱地址</label>
            <van-field v-model="email" type="email" placeholder="请输入邮箱地址" autocomplete="email" class="field-box">
                <template #left-icon>
                    <van-icon name="envelop-o" class="text-[#98A2B3] mr-2" />
                </template>
            </van-field>
        </div>

        <!-- 新密码 -->
        <div class="mb-3">
            <label class="mb-1.5 block text-left text-[12px] font-semibold text-[#344054]">新密码</label>
            <van-field v-model="newPassword" :type="showPassword ? 'text' : 'password'" placeholder="设置新密码"
                       autocomplete="new-password" class="field-box">
                <template #left-icon>
                    <van-icon name="lock" class="text-[#98A2B3] mr-2" />
                </template>
                <template #right-icon>
                    <van-icon :name="showPassword ? 'eye-o' : 'closed-eye'" class="text-[#98A2B3] cursor-pointer"
                              @click="showPassword = !showPassword" />
                </template>
            </van-field>
            <div v-if="newPassword" class="mt-2">
                <div class="flex gap-1 h-1 mb-1">
                    <div v-for="i in 4" :key="i" class="flex-1 rounded-full transition-all"
                         :class="passwordStrength.value >= i ? passwordStrength.color : 'bg-[#E5E7EB]'"></div>
                </div>
                <p class="text-left text-[11px] text-[#98A2B3]">密码强度：{{ passwordStrength.text }}</p>
            </div>
        </div>

        <!-- 确认新密码 -->
        <div class="mb-3">
            <label class="mb-1.5 block text-left text-[12px] font-semibold text-[#344054]">确认新密码</label>
            <van-field v-model="confirmPassword" :type="showConfirmPassword ? 'text' : 'password'"
                       placeholder="再次输入新密码" autocomplete="new-password" class="field-box">
                <template #left-icon>
                    <van-icon name="lock" class="text-[#98A2B3] mr-2" />
                </template>
                <template #right-icon>
                    <van-icon :name="showConfirmPassword ? 'eye-o' : 'closed-eye'"
                              class="text-[#98A2B3] cursor-pointer"
                              @click="showConfirmPassword = !showConfirmPassword" />
                </template>
            </van-field>
        </div>

        <!-- 验证码放在最后：与登录 / 注册页「先密码后验证码」的顺序保持一致 -->
        <div class="mb-3">
            <label class="mb-1.5 block text-left text-[12px] font-semibold text-[#344054]">验证码</label>
            <van-field v-model="verificationCode" type="text" placeholder="请输入验证码" class="field-box"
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

        <!-- 提交按钮 -->
        <van-button type="primary" block size="large" :class="[BTN_PRIMARY_CLASS, 'mb-3 !h-11 !min-h-11']" :loading="submitting"
                    loading-text="提交中..." @click="handleSubmit">
            重置密码
        </van-button>

        <!-- 底部登录链接 -->
        <div class="border-t border-[#EEF2F7] pt-3 text-center text-[12px] text-[#98A2B3]">
            <span>想起密码了？</span>
            <a href="#" class="ml-1 font-semibold text-[#111827] hover:text-[#3B82F6]" @click.prevent="goToLogin">返回登录</a>
        </div>
    </AuthShell>
</template>
