<script setup lang="ts">
withDefaults(defineProps<{
    title: string;
    description?: string;
    backLabel?: string;
}>(), {
    description: "",
    backLabel: "",
});

const emit = defineEmits<{
    (e: "back"): void;
}>();
</script>

<template>
    <div class="relative min-h-full overflow-hidden bg-[#EEF3FA] sm:px-6 sm:py-4 lg:px-8 lg:py-5">
        <!-- 登录 / 注册是独立认证场景，不套工作区壳层；这里用更克制的柔光底承托主卡片 -->
        <div class="pointer-events-none absolute -left-36 -top-44 h-[480px] w-[480px] rounded-full bg-[#3B82F6]/16 blur-3xl" aria-hidden="true" />
        <div class="pointer-events-none absolute -right-36 top-1/4 h-[460px] w-[460px] rounded-full bg-[#4F46E5]/12 blur-3xl" aria-hidden="true" />
        <div class="pointer-events-none absolute bottom-0 left-1/3 h-[300px] w-[520px] rounded-full bg-[#38BDF8]/10 blur-3xl" aria-hidden="true" />

        <div class="relative mx-auto flex min-h-[100dvh] w-full max-w-[1180px] items-center justify-center sm:min-h-[calc(100dvh-2rem)] lg:min-h-[calc(100dvh-2.5rem)]">
            <div class="grid min-h-[100dvh] w-full overflow-hidden bg-white sm:min-h-0 sm:rounded-[26px] sm:border sm:border-white/80 sm:shadow-[0_28px_80px_rgba(15,23,42,0.12)] lg:min-h-[640px] lg:grid-cols-[minmax(0,1fr)_480px] lg:rounded-[30px]">
                <!-- 移动端只保留一小段品牌头，避免旧版整块渐变横幅挤压表单 -->
                <section class="relative overflow-hidden bg-gradient-to-br from-[#2563EB] via-[#3B82F6] to-[#4F46E5] px-5 py-4 text-white lg:hidden">
                    <div class="pointer-events-none absolute -right-14 -top-16 h-44 w-44 rounded-full border border-white/15" aria-hidden="true" />
                    <div class="pointer-events-none absolute -bottom-20 -left-12 h-40 w-40 rounded-full bg-white/8" aria-hidden="true" />

                    <div class="relative flex items-center gap-2.5">
                        <img src="/favicon.svg" alt="" class="h-9 w-9 shrink-0" aria-hidden="true" />
                        <div>
                            <div class="text-[16px] font-bold tracking-[-0.02em]">Rust Web Template</div>
                            <div class="mt-0.5 text-[10px] text-white/70">全栈业务模板</div>
                        </div>
                    </div>

                    <h2 class="relative mt-6 max-w-[310px] text-[20px] font-bold leading-[1.25] tracking-[-0.03em]">
                        通用能力，一次配齐。
                    </h2>
                    <p class="relative mt-1.5 max-w-[320px] text-[11.5px] leading-5 text-white/74">
                        账号、权限、配置与审计都就位，专心写业务。
                    </p>
                </section>

                <!-- 桌面端品牌价值区：不重复表单标题，只讲产品能带来什么 -->
                <section class="relative hidden overflow-hidden bg-gradient-to-br from-[#1D4ED8] via-[#2563EB] to-[#4F46E5] px-11 py-9 text-white lg:flex lg:flex-col xl:px-12 xl:py-10">
                    <div class="pointer-events-none absolute -right-24 -top-20 h-72 w-72 rounded-full border border-white/12" aria-hidden="true" />
                    <div class="pointer-events-none absolute -right-6 top-16 h-40 w-40 rounded-full border border-white/10" aria-hidden="true" />
                    <div class="pointer-events-none absolute -bottom-32 -left-24 h-96 w-96 rounded-full bg-[#60A5FA]/22 blur-3xl" aria-hidden="true" />
                    <div class="pointer-events-none absolute right-12 top-1/2 h-32 w-32 rounded-[36px] border border-white/10 rotate-12" aria-hidden="true" />

                    <div class="relative flex items-center gap-3">
                        <img src="/favicon.svg" alt="" class="h-11 w-11 shrink-0" aria-hidden="true" />
                        <div>
                            <div class="text-[18px] font-bold tracking-[-0.025em]">Rust Web Template</div>
                            <div class="mt-0.5 text-[11px] text-white/68">全栈业务模板</div>
                        </div>
                    </div>

                    <div class="relative my-auto max-w-[440px] py-5">
                        <div class="mb-4 inline-flex items-center gap-2 rounded-full bg-white/12 px-3 py-1.5 text-[10px] font-semibold tracking-[0.08em] text-white/80 ring-1 ring-white/14">
                            <span class="h-1.5 w-1.5 rounded-full bg-[#A7F3D0]" />
                            简单、安全、可追踪
                        </div>
                        <h1 class="whitespace-nowrap text-[38px] font-bold leading-[1.14] tracking-[-0.045em] xl:text-[46px]">
                            通用能力，一次配齐。
                        </h1>
                        <p class="mt-4 max-w-[390px] text-[12px] leading-6 text-white/72">
                            从启动到部署，把分层结构、权限模型与审计留痕收进一套清晰的工程，少一点重复，多一点确定。
                        </p>

                        <div class="mt-6 space-y-3">
                            <div class="flex items-center gap-3.5">
                                <span class="flex h-10 w-10 shrink-0 items-center justify-center rounded-[12px] bg-white/12 ring-1 ring-white/15">
                                    <van-icon name="upgrade" size="18px" />
                                </span>
                                <div>
                                    <div class="text-[12px] font-semibold">分层清晰</div>
                                    <div class="mt-0.5 text-[10.5px] text-white/62">router / api / service / model 职责固定，并有守卫测试兜底。</div>
                                </div>
                            </div>
                            <div class="flex items-center gap-3.5">
                                <span class="flex h-10 w-10 shrink-0 items-center justify-center rounded-[12px] bg-white/12 ring-1 ring-white/15">
                                    <van-icon name="shield-o" size="18px" />
                                </span>
                                <div>
                                    <div class="text-[12px] font-semibold">安全可控</div>
                                    <div class="mt-0.5 text-[10.5px] text-white/62">双令牌会话、Casbin 权限与数据库角色最小权限。</div>
                                </div>
                            </div>
                            <div class="flex items-center gap-3.5">
                                <span class="flex h-10 w-10 shrink-0 items-center justify-center rounded-[12px] bg-white/12 ring-1 ring-white/15">
                                    <van-icon name="cluster-o" size="18px" />
                                </span>
                                <div>
                                    <div class="text-[12px] font-semibold">一套契约两端复用</div>
                                    <div class="mt-0.5 text-[10.5px] text-white/62">openapi 自动生成类型与请求函数，前台与后台共用。</div>
                                </div>
                            </div>
                        </div>
                    </div>

                    <div class="relative flex items-center gap-2 text-[10px] text-white/52">
                        <van-icon name="shield-o" size="13px" />
                        口令哈希、令牌与日志脱敏均已内置
                    </div>
                </section>

                <main class="flex min-w-0 flex-col px-5 pt-4 pb-5 sm:px-8 sm:py-8 lg:px-12 lg:py-5">
                    <div class="mx-auto flex w-full max-w-[382px] flex-1 flex-col">
                        <button
                            v-if="backLabel"
                            type="button"
                            class="mb-6 inline-flex w-fit items-center gap-1.5 rounded-lg py-1 text-[12px] font-medium text-[#667085] transition-colors hover:text-[#111827]"
                            @click="emit('back')"
                        >
                            <van-icon name="arrow-left" size="14px" />
                            {{ backLabel }}
                        </button>

                        <div class="mb-3 sm:mb-4">
                            <div class="mb-1.5 hidden text-[10px] font-bold uppercase tracking-[0.14em] text-[#A0A9B7] sm:block">
                                Account
                            </div>
                            <h1 class="text-[26px] font-bold leading-tight tracking-[-0.035em] text-[#111827] sm:text-[28px]">
                                {{ title }}
                            </h1>
                            <p v-if="description" class="mt-1.5 text-[12px] leading-5 text-[#667085]">
                                {{ description }}
                            </p>
                        </div>

                        <slot />
                    </div>

                </main>
            </div>
        </div>
    </div>
</template>
