/// <reference types="vite/client" />
/// <reference types="vite-plugin-pwa/client" />

interface ImportMetaEnv {
    /** 独立 API 基址；构建产物使用，开发态为空并走 Vite 代理 */
    readonly VITE_API_BASE_URL?: string;
    /** 阿里云 SLS WebTracking 域名（https://{project}.{region}.log.aliyuncs.com） */
    readonly VITE_SLS_BASE_URL?: string;
    /** SLS Logstore 名 */
    readonly VITE_SLS_LOGSTORE?: string;
}

interface ImportMeta {
    readonly env: ImportMetaEnv;
}

interface Window {
    $message?: {
        success(message: string): void;
        error(message: string): void;
        warning(message: string): void;
        info(message: string): void;
    };
}

/** 构建时注入的应用版本号，取自仓库根 Cargo.toml 的 workspace 版本 */
declare const __APP_VERSION__: string;
/** 构建时注入的 Git 短哈希 */
declare const __APP_COMMIT__: string;
/** 构建时注入的 ISO 8601 构建时间（+08:00） */
declare const __APP_BUILD_TIME__: string;
