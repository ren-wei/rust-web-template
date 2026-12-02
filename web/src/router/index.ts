import { createRouter, createWebHistory, type RouteRecordRaw } from "vue-router";
import { showToast } from "vant";
import { slsLog } from "@/utils/sls";
import routes from "virtual:generated-pages";
import { useAuthStore } from "@/stores/auth";
import { AUTH_LOGIN_PATH, authUrlWithRedirect, isAuthPath } from "@/utils/auth-redirect";
import { applyRouteSeo } from "@/utils/seo";

const WORKSPACE_PREFIXES = ["/dashboard", "/profile"];

function isWorkspacePath(path: string): boolean {
    return WORKSPACE_PREFIXES.some(prefix => path === prefix || path.startsWith(`${prefix}/`));
}

function layoutFor(path: string): "public" | "blank" | "workspace" {
    // 公开站只有首页；其余非工作台路径（404 等）用无壳层的空白布局
    if (path === "/") return "public";
    if (path === "/404") return "blank";
    return "workspace";
}

/** 按最终 URL 职责补布局与登录要求，避免每个页面各写一份 route block。 */
function decorateRoutes(records: RouteRecordRaw[]): RouteRecordRaw[] {
    return records.map((record) => {
        const layout = layoutFor(record.path);
        return {
            ...record,
            meta: {
                ...record.meta,
                layout,
                requiresAuth: isWorkspacePath(record.path),
            },
        };
    });
}

const router = createRouter({
    history: createWebHistory(),
    routes: [
        {
            path: "/home",
            redirect: to => ({ path: "/", query: to.query, hash: to.hash }),
        },
        {
            path: "/auth",
            redirect: to => ({ path: AUTH_LOGIN_PATH, query: to.query, hash: to.hash }),
        },
        ...decorateRoutes(routes),
        {
            path: "/:pathMatch(.*)*",
            name: "NotFound",
            component: () => import("@/pages/404.vue"),
            meta: { layout: "blank" },
        },
    ],
    scrollBehavior(to) {
        if (to.hash) {
            return { el: to.hash, behavior: "smooth" };
        }
        return undefined;
    },
});

// 发版后浏览器还挂着旧页面，去拉已 404 的 hash chunk 会动态 import 失败并白屏：
// 报一条日志，再强制刷新一次拉新资源（同一会话只自动刷一次，防刷新循环）
router.onError((failure) => {
    const msg = failure?.message ?? String(failure);
    if (!/dynamically imported module|Loading chunk|Loading CSS chunk/i.test(msg)) {
        return;
    }
    slsLog("chunk-error", { level: "error", msg, route: router.currentRoute.value.fullPath }, { throttleMs: 60_000 });
    if (!sessionStorage.getItem("chunk-error-reloaded")) {
        sessionStorage.setItem("chunk-error-reloaded", "1");
        showToast("页面资源已更新，正在重新加载");
        location.reload();
    } else {
        showToast("页面资源加载失败，请刷新重试");
    }
});

router.beforeEach((to) => {
    const authStore = useAuthStore();

    // 已登录时不再停留在登录 / 注册 / 重置密码页，直接回工作台
    if (authStore.getToken() && isAuthPath(to.path)) {
        return "/dashboard";
    }

    if (to.matched.some(record => record.meta.requiresAuth) && !authStore.getToken()) {
        return authUrlWithRedirect(to.fullPath);
    }

    return true;
});

router.afterEach(applyRouteSeo);

export default router;
