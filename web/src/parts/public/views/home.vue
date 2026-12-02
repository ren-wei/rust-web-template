<script setup lang="ts">
import { useRouter } from "vue-router";

const router = useRouter();

const goLogin = () => router.push("/auth/login");
const goRegister = () => router.push({ path: "/auth/login", query: { tab: "register" }});

/** 「了解更多」留在本页：滚到使用流程一节，不额外增加公开页 */
const scrollToWorkflow = () => {
    document.querySelector("#workflow")?.scrollIntoView({ behavior: "smooth" });
};

const features = [
    {
        title: "账号与权限",
        desc: "注册、登录、验证码、双令牌会话与注销申请已就位；RBAC 角色、菜单与接口权限由 Casbin 策略驱动，改动即时生效。",
        icon: "🔐",
    },
    {
        title: "可观测的后台",
        desc: "登录日志、操作日志与系统日志三类留痕，加上定时任务执行记录与运行中的请求快照，出问题时不用靠猜。",
        icon: "📊",
    },
    {
        title: "一套接口契约",
        desc: "后端 utoipa 注解导出 openapi.json，前端自动生成类型与请求函数，接口改动在编译期就会暴露，而不是上线后。",
        icon: "🔌",
    },
    {
        title: "从启动到部署",
        desc: "Makefile 串起迁移、生成、检查与打包；systemd socket 激活、蓝绿发布脚本与测试环境 compose 一并给到。",
        icon: "🚀",
    },
];

const steps = [
    { num: 1, title: "改标识", desc: "全局替换项目名、域名与密钥占位符，跑一遍 make check 确认契约与迁移一致", icon: "⚙️" },
    { num: 2, title: "加业务", desc: "在 migration / model / service / api / router 各层按同样的命名与分层新增模块，守卫测试会拦住越界依赖", icon: "🧩" },
    { num: 3, title: "两端接上", desc: "重新生成 api-doc，前台与后台页面复用同一份类型；菜单与接口权限在后台配置即可见", icon: "🖥️" },
];
</script>

<template>
    <div class="home">
        <!-- Hero Section -->
        <section class="hero bg-primary-bg px-4 py-14 text-center sm:px-6 sm:py-20">
            <div class="hero-content max-w-[800px] mx-auto">
                <div class="hero-badge inline-flex items-center gap-2 px-4 py-2 bg-white rounded-full text-xs text-gray-600 mb-6 sm:text-sm">
                    <span>🧱</span> Rust + Vue 全栈业务模板 · 后台与部署链路与业务无关
                </div>
                <h1 class="hero-title mb-4 text-[28px] font-bold leading-[1.2] text-gray-900 sm:text-4xl lg:text-5xl">把通用能力一次配齐</h1>
                <p class="hero-subtitle mb-4 text-[14px] text-gray-600 sm:text-lg lg:text-xl">分层清晰，契约统一，改动只在业务层</p>
                <p class="hero-desc mb-8 text-sm leading-6 text-gray-500 sm:text-base sm:leading-relaxed">
                    axum + SeaORM 的后端骨架，Vue 3 的前台与后台双站，加上权限、配置、日志、任务与发布脚本。
                    拿走脚手架，写下你的第一张业务表就能跑起来。
                </p>
                <div class="hero-actions mb-10 flex flex-wrap justify-center gap-3 sm:mb-12">
                    <button class="home-btn home-btn-primary" type="button" @click="goLogin">
                        进入工作台
                    </button>
                    <button class="home-btn home-btn-secondary" type="button" @click="goRegister">
                        注册体验
                    </button>
                </div>
            </div>
        </section>

        <!-- Features Section -->
        <section id="features" class="features px-4 py-14 sm:px-6 sm:py-20">
            <div class="section-header mb-10 text-center sm:mb-12">
                <span class="section-tag inline-block px-3 py-1 bg-primary-light text-primary rounded-full text-xs font-medium mb-4">
                    已内置的能力
                </span>
                <h2 class="section-title mb-3 text-xl font-bold text-gray-900 sm:text-2xl lg:text-3xl">
                    这些部分不用重写，也不会随业务变化
                </h2>
                <p class="section-desc text-sm text-gray-600 sm:text-base">
                    Rust Web Template 把工程侧的重复劳动固化下来，让新增一个模块只需要碰该碰的层
                </p>
            </div>
            <div class="feature-cards mx-auto grid max-w-[1200px] grid-cols-1 gap-4 sm:gap-6 md:grid-cols-2">
                <div
                    v-for="item in features"
                    :key="item.title"
                    class="feature-card rounded-2xl bg-gray-50 p-5 sm:p-8"
                >
                    <div class="feature-icon text-2xl mb-4">{{ item.icon }}</div>
                    <h3 class="feature-title text-lg font-semibold text-gray-900 mb-3">{{ item.title }}</h3>
                    <p class="feature-desc text-sm text-gray-600 leading-relaxed">{{ item.desc }}</p>
                </div>
            </div>
        </section>

        <!-- Workflow Section -->
        <section id="workflow" class="flow bg-gray-50 px-4 py-14 sm:px-6 sm:py-20">
            <div class="section-header mb-10 text-center sm:mb-12">
                <span class="section-tag inline-block px-3 py-1 bg-primary-light text-primary rounded-full text-xs font-medium mb-4">
                    使用流程
                </span>
                <h2 class="section-title text-xl font-bold text-gray-900 sm:text-2xl lg:text-3xl">三步变成自己的项目</h2>
            </div>
            <div class="flow-cards mx-auto grid max-w-[1200px] grid-cols-1 gap-4 sm:gap-6 md:grid-cols-3">
                <div v-for="step in steps" :key="step.num" class="flow-card rounded-2xl bg-white p-6 text-center shadow-sm sm:p-8">
                    <div class="flow-icon relative mb-4">
                        <div
                            class="icon-circle w-16 h-16 rounded-full flex items-center justify-center text-3xl mx-auto"
                            :class="{
                                'bg-primary-light': step.num === 1,
                                'bg-green-100': step.num === 2,
                                'bg-yellow-100': step.num === 3,
                            }"
                        >
                            {{ step.icon }}
                        </div>
                        <div class="flow-num absolute -bottom-2 left-1/2 -translate-x-1/2 w-6 h-6 rounded-full bg-primary text-white text-xs font-semibold flex items-center justify-center">
                            {{ step.num }}
                        </div>
                    </div>
                    <h3 class="flow-title text-base font-semibold text-gray-900 mt-4 mb-2">{{ step.title }}</h3>
                    <p class="flow-desc text-sm text-gray-600 leading-relaxed">{{ step.desc }}</p>
                </div>
            </div>
        </section>

        <!-- CTA Section -->
        <section class="cta bg-primary px-4 py-14 text-center text-white sm:px-6 sm:py-20">
            <h2 class="cta-title mb-3 text-xl font-bold sm:text-2xl lg:text-3xl">准备好了吗？从这里开始</h2>
            <p class="cta-desc text-sm opacity-90 mb-8 sm:text-base">克隆仓库，改一处标识，跑一遍 make dev</p>
            <div class="flex flex-wrap justify-center gap-3">
                <button class="home-btn bg-white text-primary hover:bg-gray-100" type="button" @click="goRegister">
                    注册体验
                </button>
                <button class="home-btn border border-white text-white hover:bg-white/10" type="button" @click="scrollToWorkflow">
                    看看怎么用
                </button>
            </div>
        </section>
    </div>
</template>

<style scoped>
.home-btn {
    display: inline-flex;
    min-height: 44px;
    align-items: center;
    justify-content: center;
    border-radius: 10px;
    padding: 0 24px;
    font-size: 14px;
    font-weight: 600;
    transition: background-color 0.18s ease, color 0.18s ease;
}

@media (min-width: 1024px) {
    .home-btn {
        min-height: 48px;
    }
}

.home-btn-primary {
    background: #2563eb;
    color: #fff;
}

.home-btn-primary:hover {
    background: #1d4ed8;
}

.home-btn-secondary {
    border: 1px solid #d3dae6;
    background: #fff;
    color: #111827;
}

.home-btn-secondary:hover {
    background: #f5f7ff;
}
</style>
