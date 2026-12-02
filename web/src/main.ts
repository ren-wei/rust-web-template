import { createApp } from "vue";
import { VueQueryPlugin } from "@tanstack/vue-query";
import { showToast } from "vant";
import App from "./App.vue";
import router from "./router";
import pinia from "./stores";
import "./utils/interceptors.ts";
import { logVersionBadge } from "./utils/console-version.ts";
import { prefetchTabRoutes } from "./utils/navigation.ts";
import { queryClient } from "./utils/query-client.ts";
import { initInstallPrompt, registerPwa } from "./utils/pwa.ts";
import { slsBriefError, slsLog } from "./utils/sls.ts";
import "./style.css";

logVersionBadge();

// 尽早挂上 beforeinstallprompt 监听：事件只在页面存活期间派发一次，错过就无法再主动弹出
initInstallPrompt();

/** 公开页与工作台统一走 Vant Toast，替换原后台的 Naive UI 全局消息接口。 */
window.$message = {
    success: message => showToast(message),
    error: message => showToast(message),
    warning: message => showToast(message),
    info: message => showToast(message),
};

const app = createApp(App);

app.use(pinia);
app.use(router);
app.use(VueQueryPlugin, {
    queryClient,
});

// 页面内的异常只记录并提示，不让它冒泡打断渲染与后续路由跳转
app.config.errorHandler = (error, instance, info) => {
    // 带上出错的组件名，方便在控制台定位是哪块渲染挂了
    const component = instance?.$options.name ?? "-";
    console.error("[vue error]", component, info, error);
    slsLog("js-error", { level: "error", component, info: String(info ?? ""), msg: slsBriefError(error) }, { throttleMs: 30_000 });
    showToast("页面出错了，请重试");
};

// 未被处理的 Promise 异常（如 onMounted 里没 await 的请求）不应该影响页面继续操作
window.addEventListener("unhandledrejection", (event) => {
    console.error("[unhandled rejection]", event.reason);
    slsLog("js-error", { level: "error", msg: `unhandledrejection: ${slsBriefError(event.reason)}` }, { throttleMs: 30_000 });
});

// 等首次路由解析完成再挂载：直接刷新 /auth/login 时 route.path 仍会短暂是 "/"，
// 提前挂载会先渲染一帧工作台壳层，随后才切到登录页。
void router.isReady().then(() => {
    app.mount("#app");

    // 首屏渲染完成后预取 tab 页面的代码，避免首次点击底部导航时才下载 chunk
    if (typeof window.requestIdleCallback === "function") {
        window.requestIdleCallback(() => prefetchTabRoutes());
    } else {
        window.setTimeout(() => prefetchTabRoutes(), 1500);
    }

    registerPwa();
});
