import { showDialog } from "vant";
import { registerSW } from "virtual:pwa-register";

/** iOS 判定（iPadOS 13+ 的 UA 伪装成 Macintosh，需结合触摸点数） */
export function isIOSPlatform(): boolean {
    if (typeof navigator === "undefined") {
        return false;
    }
    const ua = navigator.userAgent;
    return /iPhone|iPad|iPod/.test(ua) || (/Macintosh/.test(ua) && navigator.maxTouchPoints > 1);
}

/** iPad（含伪装成 Mac 的 iPadOS）：Safari 分享按钮在顶部工具栏，与 iPhone 的底栏不同 */
export function isIPadOS(): boolean {
    if (typeof navigator === "undefined") {
        return false;
    }
    const ua = navigator.userAgent;
    return /iPad/.test(ua) || (/Macintosh/.test(ua) && navigator.maxTouchPoints > 1);
}

/** 是否以「已安装到主屏幕」的独立形态运行 */
export function isStandaloneMode(): boolean {
    if (typeof window === "undefined") {
        return false;
    }
    return Boolean((navigator as Navigator & { standalone?: boolean }).standalone)
        || window.matchMedia("(display-mode: standalone)").matches;
}

type InstallPromptOutcome = "accepted" | "dismissed";

/** beforeinstallprompt 的事件形态（TS 标准库没有该类型） */
interface BeforeInstallPromptEvent extends Event {
    prompt: () => Promise<void>;
    userChoice: Promise<{ outcome: InstallPromptOutcome }>;
}

let deferredInstallPrompt: BeforeInstallPromptEvent | null = null;

/**
 * 监听 beforeinstallprompt 并缓存事件，供「安装到主屏幕」入口随时触发系统安装弹窗。
 * iOS Safari 从不派发该事件（走手动引导），Android / 桌面 Chrome、Edge 等支持。
 */
export function initInstallPrompt() {
    window.addEventListener("beforeinstallprompt", (event) => {
        // 拦截默认弹窗，改由用户点击入口时主动触发
        event.preventDefault();
        deferredInstallPrompt = event as BeforeInstallPromptEvent;
    });
    window.addEventListener("appinstalled", () => {
        deferredInstallPrompt = null;
    });
}

/** 触发系统安装弹窗；事件未就绪（不支持 / 还没派发）时返回 "unavailable" */
export async function requestInstall(): Promise<InstallPromptOutcome | "unavailable"> {
    if (!deferredInstallPrompt) {
        return "unavailable";
    }
    await deferredInstallPrompt.prompt();
    const { outcome } = await deferredInstallPrompt.userChoice;
    deferredInstallPrompt = null;
    return outcome;
}

/**
 * 注册 Service Worker（仅生产构建生效，开发态不缓存任何内容）。
 *
 * 更新策略为 prompt：新版本就绪时弹窗征求用户确认，
 * 避免正在提交表单或发送请求时被静默刷新。
 */
export function registerPwa() {
    if (!import.meta.env.PROD) {
        return;
    }

    registerSW({
        immediate: true,
        onNeedRefresh() {
            showDialog({
                title: "发现新版本",
                message: "刷新页面后即可继续使用最新版本。",
                showCancelButton: true,
                confirmButtonText: "立即刷新",
                cancelButtonText: "稍后再说",
            })
                .then(() => window.location.reload())
                .catch(() => {
                    // 选择「稍后再说」：保留当前版本，下次进入页面时再提示
                });
        },
    });
}
