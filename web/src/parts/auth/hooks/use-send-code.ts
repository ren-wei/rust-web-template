import { AppAuthApi } from "api-doc";
import { showToast } from "vant";
import { computed, Ref, ref } from "vue";

export function useSendCode(
    target: Ref<string>,
    purpose: AppAuthApi.ApiVerificationPurpose,
) {
    const countdown = ref(0);
    const sending = ref(false);

    const canSendCode = computed(() => {
        return !!target.value && countdown.value === 0 && !sending.value;
    });

    const sendCodeText = computed(() => {
        return countdown.value > 0 ? `${countdown.value}s后重发` : "发送验证码";
    });

    const sendCode = async() => {
        const value = target.value.trim();
        if (!value) {
            showToast("请输入邮箱地址");
            return;
        }
        if (countdown.value > 0 || sending.value) {
            return;
        }
        if (!/\S+@\S+\.\S+/.test(value)) {
            showToast("请输入有效的邮箱地址");
            return;
        }

        sending.value = true;
        try {
            await AppAuthApi.sendVerificationCode({
                target: value,
                verificationType: AppAuthApi.ApiVerificationType.Email,
                purpose,
            });
            showToast("验证码已发送");
            // 开始倒计时
            countdown.value = 60;
            const timer = setInterval(() => {
                countdown.value--;
                if (countdown.value <= 0) {
                    clearInterval(timer);
                }
            }, 1000);
        } catch {
            // 错误已由拦截器统一处理并显示
        } finally {
            // 失败时也要恢复可点击，否则用户只能干等
            sending.value = false;
        }
    };

    return { canSendCode, sendCodeText, sendCode, sending };
}
