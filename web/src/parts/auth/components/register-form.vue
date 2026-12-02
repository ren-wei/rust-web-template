<script setup lang="ts">
import { ref, computed } from "vue";
import { useRoute } from "vue-router";
import {
    Icon as VanIcon,
    Field as VanField,
    Button as VanButton,
    Checkbox as VanCheckbox,
    showToast,
} from "vant";
import { getPasswordStrength } from "../hooks/password-strength";
import { AppAuthApi } from "api-doc";
import { useSendCode } from "../hooks/use-send-code";
import { BTN_PRIMARY_CLASS } from "@/utils/ui";
import router from "@/router";
import { useAuthStore } from "@/stores/auth";
import { safeAuthRedirect } from "@/utils/auth-redirect";

const authStore = useAuthStore();
const route = useRoute();
const redirectPath = computed(() => safeAuthRedirect(route.query.redirect));

const emit = defineEmits<{
    (e: "switch-to-login"): void;
}>();

const email = ref("");
const password = ref("");
const confirmPassword = ref("");
const agreeTerms = ref(false);
const showPassword = ref(false);
const showConfirmPassword = ref(false);
const verificationCode = ref("");
const submitting = ref(false);
const showRegisterSuccess = ref(false);

const { canSendCode, sendCodeText, sendCode, sending } = useSendCode(
    email,
    AppAuthApi.ApiVerificationPurpose.Register,
);

const passwordStrength = computed(() => getPasswordStrength(password.value));

const verifyForm = () => {
    if (!email.value) {
        showToast("请输入邮箱地址");
        return false;
    }
    if (!/\S+@\S+\.\S+/.test(email.value)) {
        showToast("请输入有效的邮箱地址");
        return false;
    }
    if (password.value.length < 6) {
        showToast("密码至少 6 位");
        return false;
    }
    if (password.value !== confirmPassword.value) {
        showToast("密码不匹配");
        return false;
    }
    if (!verificationCode.value) {
        showToast("请输入验证码");
        return false;
    }
    if (!agreeTerms.value) {
        showToast("请同意服务条款");
        return false;
    }
    return true;
};

const handleRegister = async() => {
    if (!verifyForm() || submitting.value) {
        return;
    }
    submitting.value = true;
    try {
        // 注册即登录：后端在注册响应里直接带回令牌，这里存下来就直接进首页，
        // 不用再让用户切到登录页收一次登录验证码
        const { token, refreshToken } = await AppAuthApi.register({
            password: password.value,
            email: email.value,
            verificationCode: verificationCode.value,
        });
        authStore.setTokens(token, refreshToken);
        // 注册成功只在这里弹一次；确认后再进工作台，避免新页面挂载后弹窗被路由切换打断
        showRegisterSuccess.value = true;
    } catch {
        // 错误提示已由拦截器统一处理，这里不再重复显示
    } finally {
        submitting.value = false;
    }
};

const goToLogin = () => {
    emit("switch-to-login");
};

const finishRegister = async() => {
    showRegisterSuccess.value = false;
    await router.replace(redirectPath.value ?? "/dashboard");
};
</script>

<template>
    <div>
        <!-- 邮箱输入 -->
        <div class="mb-3">
            <label class="mb-1.5 block text-left text-[12px] font-semibold text-[#344054]">邮箱地址</label>
            <van-field v-model="email" type="email" placeholder="请输入邮箱地址" autocomplete="email" class="field-box">
                <template #left-icon>
                    <van-icon name="envelop-o" class="text-[#98A2B3] mr-2" />
                </template>
            </van-field>
        </div>

        <!-- 密码输入 -->
        <div class="mb-3">
            <label class="mb-1.5 block text-left text-[12px] font-semibold text-[#344054]">密码</label>
            <van-field v-model="password" :type="showPassword ? 'text' : 'password'" placeholder="创建一个强密码"
                       autocomplete="new-password" class="field-box">
                <template #left-icon>
                    <van-icon name="lock" class="text-[#98A2B3] mr-2" />
                </template>
                <template #right-icon>
                    <van-icon :name="showPassword ? 'eye-o' : 'closed-eye'" class="text-[#98A2B3] cursor-pointer"
                              @click="showPassword = !showPassword" />
                </template>
            </van-field>
            <!-- 密码强度条 -->
            <div v-if="password" class="mt-2">
                <div class="flex gap-1 h-1 mb-1">
                    <div class="flex-1 rounded-full transition-all"
                         :class="passwordStrength.value >= 1 ? passwordStrength.color : 'bg-[#E5E7EB]'"></div>
                    <div class="flex-1 rounded-full transition-all"
                         :class="passwordStrength.value >= 2 ? passwordStrength.color : 'bg-[#E5E7EB]'"></div>
                    <div class="flex-1 rounded-full transition-all"
                         :class="passwordStrength.value >= 3 ? passwordStrength.color : 'bg-[#E5E7EB]'"></div>
                    <div class="flex-1 rounded-full transition-all"
                         :class="passwordStrength.value >= 4 ? passwordStrength.color : 'bg-[#E5E7EB]'"></div>
                </div>
                <p class="text-left text-[11px] text-[#98A2B3]">密码强度：{{ passwordStrength.text }}</p>
            </div>
        </div>

        <!-- 确认密码 -->
        <div class="mb-3">
            <label class="mb-1.5 block text-left text-[12px] font-semibold text-[#344054]">确认密码</label>
            <van-field v-model="confirmPassword" :type="showConfirmPassword ? 'text' : 'password'" placeholder="再次输入密码" autocomplete="new-password" class="field-box">
                <template #left-icon>
                    <van-icon name="lock" class="text-[#98A2B3] mr-2" />
                </template>
                <template #right-icon>
                    <van-icon :name="showConfirmPassword ? 'eye-o' : 'closed-eye'" class="text-[#98A2B3] cursor-pointer"
                              @click="showConfirmPassword = !showConfirmPassword" />
                </template>
            </van-field>
        </div>

        <!-- 验证码输入 -->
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

        <!-- 同意条款 -->
        <div class="mb-3">
            <van-checkbox v-model="agreeTerms" icon-size="16px" class="text-[12px]" shape="square">
                <span class="text-[12px] leading-5 text-[#667085]">我已阅读并同意</span>
                <a href="#" class="text-[12px] font-semibold text-[#111827]">《服务条款》</a>
                <span class="text-[12px] text-[#667085]">和</span>
                <a href="#" class="text-[12px] font-semibold text-[#111827]">《隐私政策》</a>
            </van-checkbox>
        </div>

        <!-- 注册按钮 -->
        <van-button type="primary" block size="large" :class="[BTN_PRIMARY_CLASS, 'mb-3 !h-11 !min-h-11']" :loading="submitting"
                    loading-text="注册中..." @click="handleRegister">
            创建账号
        </van-button>

        <!-- 底部登录链接 -->
        <div class="border-t border-[#EEF2F7] pt-3 text-center text-[12px] text-[#98A2B3]">
            <span>已有账号？</span>
            <a href="#" class="ml-1 font-semibold text-[#111827] hover:text-[#3B82F6]" @click.prevent="goToLogin">立即登录</a>
        </div>

        <van-dialog
            v-model:show="showRegisterSuccess"
            class="register-success-dialog"
            :show-confirm-button="false"
            :close-on-click-overlay="false"
        >
            <div class="relative overflow-hidden px-5 pb-5 pt-7 text-center">
                <div class="pointer-events-none absolute -right-12 -top-14 h-40 w-40 rounded-full bg-[#DBEAFE]/80 blur-2xl" aria-hidden="true" />
                <div class="pointer-events-none absolute -left-14 top-28 h-32 w-32 rounded-full bg-[#EDE9FE]/70 blur-2xl" aria-hidden="true" />

                <div class="relative mx-auto flex h-[68px] w-[68px] items-center justify-center rounded-[22px] bg-gradient-to-br from-[#2563EB] via-[#3B82F6] to-[#60A5FA] text-white shadow-[0_14px_30px_rgba(37,99,235,0.28)] ring-[6px] ring-[#EFF6FF]">
                    <van-icon name="gift-o" size="30px" />
                </div>

                <span class="relative mt-4 inline-flex items-center gap-1 rounded-full bg-[#ECFDF5] px-2.5 py-1 text-[10px] font-bold tracking-[0.08em] text-[#16A34A]">
                    <van-icon name="success" size="11px" />
                    注册成功
                </span>
                <h2 class="relative mt-2 text-[22px] font-bold tracking-[-0.04em] text-[#111827]">感谢注册</h2>
                <p class="relative mt-1.5 text-[12px] leading-5 text-[#667085]">账号已创建，现在就能进入工作台。</p>

                <div class="relative mt-5 grid grid-cols-2 overflow-hidden rounded-[16px] border border-[#DCEAFE] bg-gradient-to-br from-[#F8FAFF] to-[#EFF6FF]">
                    <div class="px-2 py-3.5">
                        <p class="text-[10px] font-semibold text-[#667085]">登录状态</p>
                        <p class="mt-1 text-[23px] font-bold leading-none tracking-[-0.04em] text-[#111827]">有效</p>
                        <p class="mt-1.5 text-[10px] text-[#98A2B3]">令牌已写入本机</p>
                    </div>
                    <div class="border-l border-[#DCEAFE] px-2 py-3.5">
                        <p class="text-[10px] font-semibold text-[#667085]">权限范围</p>
                        <p class="mt-1 text-[23px] font-bold leading-none tracking-[-0.04em] text-[#111827]">普通</p>
                        <p class="mt-1.5 text-[10px] text-[#98A2B3]">按角色分配可见菜单</p>
                    </div>
                </div>

                <button type="button" :class="[BTN_PRIMARY_CLASS, 'mt-5']" @click="finishRegister">开始使用</button>
                <!-- 新人礼包、试用额度这类业务权益接好接口后加在这里 -->
                <p class="mt-3 text-[10px] text-[#98A2B3]">业务权益接入后展示在这里</p>
            </div>
        </van-dialog>
    </div>
</template>

<style scoped>
:global(.register-success-dialog) {
    width: min(360px, calc(100vw - 40px));
    overflow: hidden;
    border-radius: 24px;
}

:global(.register-success-dialog .van-dialog__content) {
    padding: 0;
}
</style>
