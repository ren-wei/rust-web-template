<script setup lang="ts">
import { computed, onMounted, ref } from "vue";
import { useRouter } from "vue-router";
import { useMutation, useQuery } from "@tanstack/vue-query";
import { AppAccountApi, AppAuthApi } from "api-doc";
import { showConfirmDialog, showToast } from "vant";
import { useProfileStore } from "@/parts/profile/stores/profile";
import { formatTimestamp } from "@/utils/date";
import { goBack } from "@/utils/navigation";
import DesktopPageHeader from "@/components/desktop-page-header.vue";

const router = useRouter();
const profileStore = useProfileStore();

const showPasswordDialog = ref(false);
const oldPassword = ref("");
const newPassword = ref("");
const confirmPassword = ref("");

// 注销申请：`none` 未申请 / `pending` 冻结期内（可撤销） / `deleted` 已结束
const deletionQuery = useQuery({
    queryKey: ["app-account-deletion-status"],
    queryFn: () => AppAccountApi.getDeletionStatus(),
});
const deletion = computed(() => deletionQuery.data.value ?? null);
const deletionStatusText = computed(() => {
    if (deletion.value?.status === "pending") return "冻结中，可撤销";
    if (deletion.value?.status === "deleted") return "已注销";
    return "未申请";
});

const showDeletionDialog = ref(false);
const deletionPassword = ref("");
const deletionConfirmText = ref("");

const refetchDeletionStatus = () => deletionQuery.refetch();

const requestDeletionMutation = useMutation({
    mutationFn: () => AppAccountApi.requestDeletion({
        password: deletionPassword.value,
        confirmText: deletionConfirmText.value,
    }),
});

const cancelDeletionMutation = useMutation({
    mutationFn: () => AppAccountApi.cancelDeletion(),
});

onMounted(() => {
    if (!profileStore.isLoaded) {
        profileStore.fetchProfile();
    }
});

const emailText = computed(() => profileStore.userInfo?.email || "");
const phoneText = computed(() => profileStore.userInfo?.phoneNumber || "");
const lastLoginText = computed(() => (
    profileStore.userInfo?.lastLoginAt ? formatTimestamp(profileStore.userInfo.lastLoginAt) : "—"
));

const changePasswordMutation = useMutation({
    mutationFn: () => AppAuthApi.changePassword({
        oldPassword: oldPassword.value,
        newPassword: newPassword.value,
    }),
});

const openPasswordDialog = () => {
    oldPassword.value = "";
    newPassword.value = "";
    confirmPassword.value = "";
    showPasswordDialog.value = true;
};

const openDeletionDialog = () => {
    deletionPassword.value = "";
    deletionConfirmText.value = "";
    showDeletionDialog.value = true;
};

/** 后端按确认文本做二次校验：文案不一致直接拒绝，前端先挡一次省一次往返 */
const confirmDeletion = async() => {
    if (deletionPassword.value.length < 6) {
        showToast("请输入当前密码");
        return false;
    }
    if (deletionConfirmText.value !== "注销账号") {
        showToast("请输入「注销账号」四个字确认");
        return false;
    }

    try {
        await requestDeletionMutation.mutateAsync();
        showToast("已提交注销申请");
        await refetchDeletionStatus();
        return true;
    } catch {
        // 密码错误等由请求拦截器统一提示
        return false;
    }
};

const onCancelDeletion = async() => {
    try {
        await cancelDeletionMutation.mutateAsync();
        showToast("已撤销注销申请");
    } catch {
        // 错误已由拦截器统一提示
    } finally {
        await refetchDeletionStatus();
    }
};

const beforeClose = async(action: string) => {
    if (action !== "confirm") {
        return true;
    }

    if (oldPassword.value.length < 6) {
        showToast("请输入当前密码");
        return false;
    }
    if (newPassword.value.length < 6 || newPassword.value.length > 100) {
        showToast("新密码需 6-100 个字符");
        return false;
    }
    if (newPassword.value !== confirmPassword.value) {
        showToast("两次输入的新密码不一致");
        return false;
    }
    if (newPassword.value === oldPassword.value) {
        showToast("新密码不能与当前密码相同");
        return false;
    }

    try {
        await changePasswordMutation.mutateAsync();
        showToast("密码已修改");
        return true;
    } catch {
        // 旧密码错误等由请求拦截器统一提示
        return false;
    }
};

const onLogout = async() => {
    try {
        await showConfirmDialog({
            title: "退出登录",
            message: "退出后需要重新登录才能继续使用工作台。",
            confirmButtonText: "退出登录",
            confirmButtonColor: "#EF4444",
        });
    } catch {
        return;
    }

    await profileStore.logout();
    router.replace("/auth/login");
};
</script>

<template>
    <div class="min-h-full pb-10 lg:mx-auto lg:w-full lg:max-w-[760px] lg:px-7 lg:pb-8 lg:pt-6">
        <DesktopPageHeader
            eyebrow="Account"
            title="账号安全"
            description="管理登录密码与账号绑定信息。"
        />

        <van-nav-bar
            title="账号安全"
            left-arrow
            :border="false"
            class="bg-white"
            @click-left="goBack()"
        />

        <div class="px-4 pt-4">
            <div class="overflow-hidden rounded-[20px] bg-white shadow-[0_8px_30px_rgba(15,23,42,0.04)]">
                <div class="flex items-center gap-3 border-t border-[#EEF2F7] px-4 py-4 first:border-t-0">
                    <span class="flex h-9 w-9 shrink-0 items-center justify-center rounded-xl bg-[#F5F3FF] text-[#7C3AED]">
                        <van-icon name="lock" size="18px" />
                    </span>
                    <span class="min-w-0 flex-1">
                        <span class="block text-[14px] font-semibold text-[#111827]">登录密码</span>
                        <span class="mt-0.5 block text-[12px] text-[#98A2B3]">建议定期更换，修改后其他设备需重新登录</span>
                    </span>
                    <button
                        class="h-[30px] shrink-0 rounded-full bg-[#EFF6FF] px-3 text-[12px] font-semibold text-[#111827]"
                        type="button"
                        @click="openPasswordDialog"
                    >
                        修改
                    </button>
                </div>

                <div class="flex items-center gap-3 border-t border-[#EEF2F7] px-4 py-4">
                    <span class="flex h-9 w-9 shrink-0 items-center justify-center rounded-xl bg-[#EFF6FF] text-[#3B82F6]">
                        <van-icon name="envelop-o" size="18px" />
                    </span>
                    <span class="min-w-0 flex-1">
                        <span class="block text-[14px] font-semibold text-[#111827]">绑定邮箱</span>
                        <span class="mt-0.5 block truncate text-[12px] text-[#98A2B3]">{{ emailText || "未绑定" }}</span>
                    </span>
                    <span
                        class="shrink-0 rounded-full px-2.5 py-1 text-[11px] font-semibold"
                        :class="emailText ? 'bg-[#ECFDF5] text-[#16A34A]' : 'bg-[#FFF8EB] text-[#B45309]'"
                    >
                        {{ emailText ? "已绑定" : "未绑定" }}
                    </span>
                </div>

                <div class="flex items-center gap-3 border-t border-[#EEF2F7] px-4 py-4">
                    <span class="flex h-9 w-9 shrink-0 items-center justify-center rounded-xl bg-[#ECFDF5] text-[#16A34A]">
                        <van-icon name="phone-o" size="18px" />
                    </span>
                    <span class="min-w-0 flex-1">
                        <span class="block text-[14px] font-semibold text-[#111827]">绑定手机</span>
                        <span class="mt-0.5 block truncate text-[12px] text-[#98A2B3]">{{ phoneText || "未绑定" }}</span>
                    </span>
                    <span
                        class="shrink-0 rounded-full px-2.5 py-1 text-[11px] font-semibold"
                        :class="phoneText ? 'bg-[#ECFDF5] text-[#16A34A]' : 'bg-[#FFF8EB] text-[#B45309]'"
                    >
                        {{ phoneText ? "已绑定" : "未绑定" }}
                    </span>
                </div>

                <div class="flex items-center gap-3 border-t border-[#EEF2F7] px-4 py-4">
                    <span class="flex h-9 w-9 shrink-0 items-center justify-center rounded-xl bg-[#F3F4F6] text-[#667085]">
                        <van-icon name="clock-o" size="18px" />
                    </span>
                    <span class="min-w-0 flex-1">
                        <span class="block text-[14px] font-semibold text-[#111827]">上次登录</span>
                        <span class="mt-0.5 block text-[12px] text-[#98A2B3]">{{ lastLoginText }}</span>
                    </span>
                </div>
            </div>

            <p class="mt-3 px-1 text-[12px] leading-5 text-[#98A2B3]">
                邮箱与手机号暂不支持自助换绑，如需变更请联系管理员。
            </p>

            <!-- 注销申请：冻结期内可撤销，冻结期天数由系统配置项控制 -->
            <div class="mt-3 overflow-hidden rounded-[20px] bg-white shadow-[0_8px_30px_rgba(15,23,42,0.04)]">
                <div class="flex items-center gap-3 px-4 py-4">
                    <span class="flex h-9 w-9 shrink-0 items-center justify-center rounded-xl bg-[#FEF2F2] text-[#EF4444]">
                        <van-icon name="delete-o" size="18px" />
                    </span>
                    <span class="min-w-0 flex-1">
                        <span class="block text-[14px] font-semibold text-[#111827]">账号注销</span>
                        <span class="mt-0.5 block truncate text-[12px] text-[#98A2B3]">{{ deletionStatusText }}</span>
                    </span>
                    <button
                        v-if="deletion?.status === 'pending'"
                        class="shrink-0 rounded-full bg-[#F3F4F6] px-3 py-1.5 text-[11px] font-semibold text-[#111827]"
                        type="button"
                        @click="onCancelDeletion"
                    >
                        撤销申请
                    </button>
                    <button
                        v-else
                        class="shrink-0 rounded-full bg-[#FEF2F2] px-3 py-1.5 text-[11px] font-semibold text-[#EF4444]"
                        type="button"
                        @click="openDeletionDialog"
                    >
                        申请注销
                    </button>
                </div>
            </div>

            <button
                class="mt-3 flex h-[52px] w-full items-center justify-center rounded-[20px] bg-white text-[14px] font-semibold text-[#EF4444] shadow-[0_8px_30px_rgba(15,23,42,0.04)] transition-transform active:scale-[0.99]"
                type="button"
                @click="onLogout"
            >
                退出登录
            </button>
        </div>

        <van-dialog
            v-model:show="showPasswordDialog"
            title="修改密码"
            confirm-button-text="保存"
            cancel-button-text="取消"
            show-cancel-button
            :lazy-render="false"
            :before-close="beforeClose"
        >
            <div class="space-y-3 px-4 py-5">
                <van-field
                    v-model="oldPassword"
                    type="password"
                    label="当前密码"
                    placeholder="请输入当前密码"
                    :border="false"
                    class="rounded-xl bg-[#F5F5F7]"
                />
                <van-field
                    v-model="newPassword"
                    type="password"
                    label="新密码"
                    placeholder="6-100 个字符"
                    :border="false"
                    class="rounded-xl bg-[#F5F5F7]"
                />
                <van-field
                    v-model="confirmPassword"
                    type="password"
                    label="确认新密码"
                    placeholder="请再次输入新密码"
                    :border="false"
                    class="rounded-xl bg-[#F5F5F7]"
                />
            </div>
        </van-dialog>
        <van-dialog
            v-model:show="showDeletionDialog"
            title="申请注销账号"
            confirm-button-text="提交申请"
            cancel-button-text="取消"
            show-cancel-button
            :lazy-render="false"
            :before-close="confirmDeletion"
        >
            <div class="space-y-3 px-4 py-5">
                <p class="text-[12px] leading-5 text-[#667085]">
                    提交后进入冻结期，期内仍可登录并撤销；冻结期结束才真正注销。
                </p>
                <van-field
                    v-model="deletionPassword"
                    type="password"
                    label="当前密码"
                    placeholder="请输入当前密码"
                    :border="false"
                    class="rounded-xl bg-[#F5F5F7]"
                />
                <van-field
                    v-model="deletionConfirmText"
                    label="确认文本"
                    placeholder="请输入「注销账号」"
                    :border="false"
                    class="rounded-xl bg-[#F5F5F7]"
                />
            </div>
        </van-dialog>
    </div>
</template>
