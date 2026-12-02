<script setup lang="ts">
import { computed, ref } from "vue";
import { isIPadOS } from "@/utils/pwa";
import ShareUpIcon from "@/assets/icons/share-ios.svg";
import MoreLinesIcon from "@/assets/icons/more-lines.svg";

defineEmits<{
    close: [];
}>();

const isIPad = computed(() => isIPadOS());

/**
 * iOS 26 Safari 有精简/底部/顶部多种标签页布局，「共享」有时还会被收进「≡ 更多」（三条横线按钮），
 * 网页侧没有任何 API 能检测到工具栏形态，只能让用户一步确认地址栏位置。
 * iPhone 默认地址栏在底部；iPad Safari 工具栏固定在顶部。
 */
const toolbarAtBottom = ref(!isIPadOS());
const barLabel = computed(() => (toolbarAtBottom.value ? "Safari 底部栏" : "Safari 顶部栏"));
</script>

<template>
    <!-- Safari 不提供 Web App 安装的 JS API，只能引导用户手动「共享 → 添加到主屏幕」 -->
    <Teleport to="body">
        <div
            class="fixed inset-0 z-[3000] flex flex-col justify-center bg-[rgba(10,14,26,0.9)] px-7 pb-24 pt-14 text-white"
            @click.self="$emit('close')"
        >
            <div>
                <h3 class="text-[20px] font-bold leading-snug">安装 Rust Web Template</h3>
                <p class="mt-1.5 text-[13px] leading-relaxed text-white/70">
                    添加到主屏幕后，像 App 一样全屏打开，启动与切换更快一步。
                </p>
            </div>

            <!-- 工具栏布局检测不到，让用户点一下确认，文案与箭头方向随之切换 -->
            <div v-if="!isIPad" class="mt-5 flex items-center gap-2">
                <span class="text-[12px] text-white/60">你的地址栏在？</span>
                <button
                    type="button"
                    class="h-7 rounded-full px-3 text-[12px] font-semibold transition-colors"
                    :class="toolbarAtBottom ? 'bg-white text-[#111827]' : 'bg-white/15 text-white/80'"
                    @click="toolbarAtBottom = true"
                >
                    底部
                </button>
                <button
                    type="button"
                    class="h-7 rounded-full px-3 text-[12px] font-semibold transition-colors"
                    :class="!toolbarAtBottom ? 'bg-white text-[#111827]' : 'bg-white/15 text-white/80'"
                    @click="toolbarAtBottom = false"
                >
                    顶部
                </button>
            </div>

            <ol class="mt-5 space-y-4 text-[14px] leading-relaxed">
                <li class="flex items-start gap-3">
                    <span class="mt-[3px] flex h-6 w-6 shrink-0 items-center justify-center rounded-full bg-white/15 text-[12px] font-semibold">1</span>
                    <span>
                        <span>
                            在{{ barLabel }}点
                            <span class="mx-0.5 inline-flex h-7 w-7 items-center justify-center rounded-[8px] bg-white/15 align-middle">
                                <ShareUpIcon class="h-[15px] w-[15px]" aria-hidden="true" />
                            </span>
                            共享按钮
                        </span>
                        <span class="mt-1 block text-[12px] text-white/60">
                            没看到的话，点{{ barLabel }}的
                            <span class="mx-0.5 inline-flex h-[18px] w-[18px] items-center justify-center rounded-[5px] bg-white/15 align-middle">
                                <MoreLinesIcon class="h-[10px] w-[10px]" aria-hidden="true" />
                            </span>
                            「更多」按钮，再选「共享」
                        </span>
                    </span>
                </li>
                <li class="flex items-start gap-3">
                    <span class="mt-[3px] flex h-6 w-6 shrink-0 items-center justify-center rounded-full bg-white/15 text-[12px] font-semibold">2</span>
                    <span>在菜单中选择「添加到主屏幕」</span>
                </li>
                <li class="flex items-start gap-3">
                    <span class="mt-[3px] flex h-6 w-6 shrink-0 items-center justify-center rounded-full bg-white/15 text-[12px] font-semibold">3</span>
                    <span>点击「添加」确认安装</span>
                </li>
            </ol>

            <!-- 浮动指引：真实按钮在视口外，只标方向，避免做成按钮样式误导点击 -->
            <div
                v-if="toolbarAtBottom"
                class="pointer-events-none absolute inset-x-0 bottom-8 flex flex-col items-center gap-1"
            >
                <span class="text-[12px] text-white/80">共享按钮在这头的工具栏</span>
                <van-icon name="arrow-down" class="tpl-install-float text-[24px]" />
            </div>
            <div
                v-else
                class="pointer-events-none absolute right-5 top-3 flex flex-col items-center gap-1"
            >
                <van-icon name="arrow-up" class="tpl-install-float-up text-[24px]" />
                <span class="text-[12px] text-white/80">共享按钮在这头的工具栏</span>
            </div>

            <button
                class="mt-9 h-11 shrink-0 rounded-full bg-white text-[15px] font-semibold text-[#111827] active:opacity-90"
                type="button"
                @click="$emit('close')"
            >
                我知道了
            </button>
        </div>
    </Teleport>
</template>

<style scoped>
/* 浮动指引：向 Safari 工具栏方向反复弹动，提示共享按钮位置 */
.tpl-install-float {
    animation: tpl-install-bounce-down 1.4s ease-in-out infinite;
}

.tpl-install-float-up {
    animation: tpl-install-bounce-up 1.4s ease-in-out infinite;
}

@keyframes tpl-install-bounce-down {
    0%,
    100% {
        transform: translateY(0);
    }
    50% {
        transform: translateY(10px);
    }
}

@keyframes tpl-install-bounce-up {
    0%,
    100% {
        transform: translateY(0);
    }
    50% {
        transform: translateY(-10px);
    }
}

@media (prefers-reduced-motion: reduce) {
    .tpl-install-float,
    .tpl-install-float-up {
        animation: none;
    }
}
</style>
