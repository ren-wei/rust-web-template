import router from "@/router";
import { showLoadingToast, type ToastWrapperInstance } from "vant";

/** 导航超过这个时间还没完成才提示加载，正常的快速跳转不打扰用户 */
const LOADING_DELAY = 300;

let timer: ReturnType<typeof setTimeout> | undefined;
let toast: ToastWrapperInstance | undefined;

const clearTimer = () => {
    if (timer !== undefined) {
        clearTimeout(timer);
        timer = undefined;
    }
};

const startLoading = () => {
    clearTimer();
    timer = setTimeout(() => {
        timer = undefined;
        toast = showLoadingToast({ message: "加载中...", forbidClick: true, duration: 0 });
    }, LOADING_DELAY);
};

/** 导航成功或失败都要收掉提示：留着遮罩会挡住后续点击，看起来就像「进不去新页面」 */
export const stopNavigationLoading = () => {
    clearTimer();
    toast?.close();
    toast = undefined;
};

/** 有明确层级关系的子页面，刷新或直链打开时回到其逻辑父页面 */
const LOGICAL_PARENT_PATHS: Record<string, string> = {
    "/profile/edit": "/profile",
    "/profile/account-security": "/profile",
};

/**
 * 返回上一页；刷新深链或直接打开子页面时没有站内历史，回到逻辑父页面，
 * 没有明确父页面时按布局回到首页。用 replace 避免用户再次后退时回到已经失效的子页面。
 */
export const goBack = (fallback?: string) => {
    if (router.options.history.state.back) {
        router.back();
        return;
    }

    const { path, meta } = router.currentRoute.value;
    const logicalParent = LOGICAL_PARENT_PATHS[path];
    const home = meta.layout === "public" ? "/" : "/dashboard";
    void router.replace(fallback ?? logicalParent ?? home);
};

router.beforeEach(() => {
    startLoading();
    return true;
});

router.afterEach(() => {
    stopNavigationLoading();
});

// 懒加载的页面 chunk 下载失败时，导航会中断；这里兜底收掉提示并记录，避免卡在遮罩里
router.onError((error) => {
    stopNavigationLoading();
    console.error("[router error]", error);
});

/** 底部 tab 对应的页面 */
const TAB_PATHS = ["/dashboard", "/profile"];

/**
 * 预取 tab 页面的代码 chunk：
 * 页面是异步路由，首次点击时才下载 chunk，弱网下会明显卡顿；空闲时提前拉取即可消除
 */
export const prefetchTabRoutes = () => {
    TAB_PATHS.forEach((path) => {
        router.resolve(path).matched.forEach((record) => {
            const loader = record.components?.default as unknown;
            if (typeof loader === "function") {
                (loader as () => unknown)();
            }
        });
    });
};
