<script setup lang="ts">
import { computed, nextTick, ref, watch } from "vue";
import { useRoute } from "vue-router";
import TopNav from "@/components/top-nav.vue";
import BottomNav from "@/components/bottom-nav.vue";
import DesktopSidebar from "@/components/desktop-sidebar.vue";
import DesktopTopbar from "@/components/desktop-topbar.vue";
import PublicNavbar from "@/components/public/navbar.vue";
import PublicFooter from "@/components/public/footer.vue";
import { cacheEpoch } from "@/utils/query-client";
import { isAuthPath } from "@/utils/auth-redirect";
import { isIOSPlatform, isStandaloneMode } from "@/utils/pwa";

const route = useRoute();

const layout = computed(() => String(route.meta.layout ?? "workspace"));

/** 页面滚动发生在这个容器里（不是 window），按 fullPath 保存与恢复 */
const scrollContainer = ref<HTMLElement | null>(null);

/** 按 fullPath 记录滚动位置：从搜索页返回列表页时，筛选、分页与滚动位置一起恢复 */
const scrollPositions = new Map<string, number>();
let currentScrollKey = route.fullPath;
let scrollFrame = 0;

const onScroll = () => {
    if (scrollFrame) return;
    scrollFrame = window.requestAnimationFrame(() => {
        scrollFrame = 0;
        if (scrollContainer.value) {
            scrollPositions.set(currentScrollKey, scrollContainer.value.scrollTop);
        }
    });
};

watch(() => route.fullPath, async(to, from) => {
    if (scrollFrame) {
        window.cancelAnimationFrame(scrollFrame);
        scrollFrame = 0;
    }
    scrollPositions.set(from, scrollContainer.value?.scrollTop ?? 0);
    currentScrollKey = to;
    await nextTick();
    window.requestAnimationFrame(() => {
        if (scrollContainer.value) {
            scrollContainer.value.scrollTop = scrollPositions.get(to) ?? 0;
        }
    });
});

// 仅顶层页面显示全局顶部/底部导航
const showTopNavRoutes = ["/dashboard", "/profile"];
const showBottomNavRoutes = ["/dashboard", "/profile"];

const shouldTopShowNav = () => showTopNavRoutes.includes(route.path);

const shouldBottomShowNav = () => showBottomNavRoutes.includes(route.path);

/** 登录与 404 不套桌面工作区壳层；其余页面共用侧栏与顶栏 */
const isAppShell = computed(() => layout.value === "workspace" && !isAuthPath(route.path) && route.name !== "NotFound");

/** iOS 26+ 会对已安装 PWA 的状态栏区域做系统级渐进模糊且无官方开关；
 * 社区实测唯一可行的规避：视口最顶部放一个纯色 fixed 元素，系统即改用该纯色铺状态栏区域。
 * 只在「iOS + 已添加到主屏幕」时渲染，普通浏览器与桌面窗口不出现这条色带。 */
const isPwaIOS = isIOSPlatform() && isStandaloneMode();

/** 纯色条取所在布局的顶部底色：workspace 为外壳底色，公开页与空白页为白 */
const statusBarSolidColor = computed(() => (layout.value === "workspace" ? "#F5F5F7" : "#FFFFFF"));
</script>

<template>
    <div v-if="isPwaIOS" class="tpl-status-bar-solid" :style="{ backgroundColor: statusBarSolidColor }" aria-hidden="true" />
    <div v-if="layout === 'public'" class="tpl-public-shell flex min-h-screen flex-col bg-white">
        <PublicNavbar />
        <main class="flex-1 pt-16">
            <router-view />
        </main>
        <PublicFooter />
    </div>
    <div v-else-if="layout === 'blank'" class="tpl-public-shell min-h-screen bg-white">
        <router-view />
    </div>
    <div v-else class="relative isolate flex h-[100dvh] bg-[#F5F5F7]">
        <!-- 全部页面（含详情 / 创建 / 登录这类子页面）共用同一张氛围底（柔光光斑），
             页面自身不再铺底色，卡片与导航栏这些「面」浮在光斑之上 -->
        <div class="tpl-ambient" aria-hidden="true" />
        <DesktopSidebar v-if="isAppShell" />
        <div class="flex min-w-0 flex-1 flex-col">
            <TopNav v-if="shouldTopShowNav()" class="lg:hidden" />
            <DesktopTopbar v-if="isAppShell" />
            <div class="flex min-h-0 flex-1">
                <div
                    id="app-scroll"
                    ref="scrollContainer"
                    class="tpl-hide-scrollbar min-h-0 min-w-0 flex-1 overflow-auto"
                    :class="[
                        shouldBottomShowNav() ? 'pb-20 lg:pb-0' : ''
                    ]"
                    @scroll.passive="onScroll"
                >
                    <div class="w-full">
                        <router-view v-slot="{ Component, route: currentRoute }">
                            <keep-alive :key="cacheEpoch">
                                <component
                                    :is="Component"
                                    v-if="currentRoute.meta.keepAlive"
                                    :key="currentRoute.path"
                                />
                            </keep-alive>
                            <component
                                :is="Component"
                                v-if="!currentRoute.meta.keepAlive"
                                :key="currentRoute.path"
                            />
                        </router-view>
                    </div>
                </div>
            </div>
            <BottomNav v-if="shouldBottomShowNav()" class="lg:hidden" />
        </div>
    </div>
</template>
