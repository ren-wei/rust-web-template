interface ImportMetaEnv {
    /** 独立 API 基址；构建产物使用，开发态为空并走 Vite 代理 */
    readonly VITE_API_BASE_URL: string;
    /** 主域前台站地址，「返回官网」使用 */
    readonly VITE_WEB_BASE_URL: string;
}

interface Window {
    $message?: import("naive-ui").MessageApi;
    $dialog?: import("naive-ui").DialogApi;
}

/** 构建时注入的应用版本号，取自仓库根 Cargo.toml 的 workspace 版本 */
declare const __APP_VERSION__: string;
/** 构建时注入的 Git 短哈希 */
declare const __APP_COMMIT__: string;
/** 构建时注入的 ISO 8601 构建时间（+08:00） */
declare const __APP_BUILD_TIME__: string;
