<script setup lang="ts">
import { computed, ref } from "vue";
import { useRoute } from "vue-router";
import AuthShell from "@/parts/auth/components/auth-shell.vue";
import LoginForm from "@/parts/auth/components/login-form.vue";
import RegisterForm from "@/parts/auth/components/register-form.vue";

const route = useRoute();

// 官网/推广物料的「免费注册」入口会带 `?tab=register` 进来，直接落在注册页签
const activeTab = ref<"login" | "register">(route.query.tab === "register" ? "register" : "login");

const pageCopy = computed(() => (activeTab.value === "login"
    ? {
        title: "欢迎回来",
        description: "登录后继续管理你的账号与业务数据。",
    }
    : {
        title: "创建账号",
        description: "注册后即可使用账号体系、工作台与审计能力。",
    }));
</script>

<template>
    <AuthShell :title="pageCopy.title" :description="pageCopy.description">
        <!-- 登录 / 注册共用同一张认证卡片：切换页签时只替换下方表单，避免页面跳转和高度跳动 -->
        <div class="mb-3 grid grid-cols-2 rounded-[14px] bg-[#F3F4F6] p-1 sm:mb-4" role="tablist" aria-label="登录或注册">
            <button
                type="button"
                role="tab"
                class="h-8 rounded-[10px] text-[12px] font-semibold transition-all"
                :class="activeTab === 'login' ? 'bg-white text-[#111827] shadow-[0_1px_3px_rgba(15,23,42,0.09)]' : 'text-[#667085] hover:text-[#111827]'"
                :aria-selected="activeTab === 'login'"
                @click="activeTab = 'login'"
            >
                登录
            </button>
            <button
                type="button"
                role="tab"
                class="h-8 rounded-[10px] text-[12px] font-semibold transition-all"
                :class="activeTab === 'register' ? 'bg-white text-[#111827] shadow-[0_1px_3px_rgba(15,23,42,0.09)]' : 'text-[#667085] hover:text-[#111827]'"
                :aria-selected="activeTab === 'register'"
                @click="activeTab = 'register'"
            >
                注册
            </button>
        </div>

        <!-- 两个表单叠在同一个网格单元里：隐藏的一方用 invisible 保留占位，
             卡片始终按较高的一侧撑开，切换页签时高度不再跳变。 -->
        <div class="grid">
            <LoginForm
                class="col-start-1 row-start-1"
                :class="activeTab === 'login' ? '' : 'invisible'"
                :aria-hidden="activeTab !== 'login'"
                @switch-to-register="activeTab = 'register'"
            />
            <RegisterForm
                class="col-start-1 row-start-1"
                :class="activeTab === 'register' ? '' : 'invisible'"
                :aria-hidden="activeTab !== 'register'"
                @switch-to-login="activeTab = 'login'"
            />
        </div>
    </AuthShell>
</template>
