<script setup lang="ts">
import { onMounted, ref } from "vue";
import { showToast } from "vant";
import { useProfileStore } from "@/parts/profile/stores/profile";
import { goBack } from "@/utils/navigation";
import DesktopPageHeader from "@/components/desktop-page-header.vue";

const profileStore = useProfileStore();
const username = ref("");
const saving = ref(false);

onMounted(async() => {
    if (!profileStore.isLoaded) {
        await profileStore.fetchProfile();
    }
    username.value = profileStore.userInfo?.username || "";
});

const save = async() => {
    const value = username.value.trim();
    if (!value) {
        showToast("请输入用户名");
        return;
    }
    if (value.length > 50) {
        showToast("用户名不能超过 50 个字符");
        return;
    }

    saving.value = true;
    try {
        await profileStore.updateUsername(value);
        username.value = value;
        showToast("资料已更新");
        goBack();
    } catch {
        // 错误由请求拦截器统一提示
    } finally {
        saving.value = false;
    }
};
</script>

<template>
    <div class="min-h-full pb-10 lg:mx-auto lg:w-full lg:max-w-[760px] lg:px-7 lg:pb-8 lg:pt-6">
        <DesktopPageHeader
            eyebrow="Account"
            title="编辑资料"
            description="用户名只作为显示名，可随时修改，也允许与他人相同。"
        />

        <van-nav-bar
            title="编辑资料"
            left-arrow
            :border="false"
            class="bg-white"
            @click-left="goBack()"
        />

        <div class="px-4 pt-4">
            <section class="rounded-[20px] bg-white p-4 shadow-[0_8px_30px_rgba(15,23,42,0.04)]">
                <label class="mb-2 block text-[12px] font-semibold text-[#344054]">用户名</label>
                <van-field
                    v-model="username"
                    maxlength="50"
                    show-word-limit
                    clearable
                    placeholder="请输入用户名"
                    :border="false"
                    class="rounded-xl bg-[#F5F5F7]"
                />
                <p class="mt-2 text-[12px] leading-5 text-[#98A2B3]">
                    用户名仅用于页面展示，不能用于登录。登录请使用邮箱或手机号。
                </p>
            </section>

            <van-button
                type="primary"
                block
                size="large"
                :loading="saving"
                loading-text="保存中..."
                class="mt-4"
                @click="save"
            >
                保存
            </van-button>
        </div>
    </div>
</template>
