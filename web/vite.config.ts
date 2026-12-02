/* eslint-disable new-cap */
import { defineConfig, loadEnv } from "vite";
import vue from "@vitejs/plugin-vue";
import Components from "unplugin-vue-components/vite";
import { VantResolver } from "unplugin-vue-components/resolvers";
import pages from "vite-plugin-pages";
import { VitePWA } from "vite-plugin-pwa";
import tailwindcss from "@tailwindcss/vite";
import svgLoader from "vite-svg-loader";
import path from "path";
import fs from "node:fs";
import { execFileSync } from "node:child_process";

/**
 * 版本号取仓库根 Cargo.toml 的 workspace 版本，避免前后端各维护一份
 * （独立拷贝出 web 目录构建时读不到，退回 0.0.0）
 */
const readAppVersion = (): string => {
    try {
        const cargoToml = fs.readFileSync(path.resolve(__dirname, "../Cargo.toml"), "utf-8");
        const workspaceSection = cargoToml.split("[workspace.package]")[1] ?? "";
        return workspaceSection.match(/version\s*=\s*"([^"]+)"/)?.[1] ?? "0.0.0";
    } catch {
        return "0.0.0";
    }
};

/** 构建产物的提交短哈希；非 Git 工作区（例如独立拷贝）回退为 unknown */
const readGitShortHash = (): string => {
    try {
        return execFileSync("git", ["rev-parse", "--short=7", "HEAD"], {
            cwd: path.resolve(__dirname, ".."),
            encoding: "utf-8",
            stdio: ["ignore", "pipe", "ignore"],
        }).trim() || "unknown";
    } catch {
        return "unknown";
    }
};

/** 构建时间统一按 ISO 8601 的 +08:00 格式展示，避免部署环境时区不同 */
const formatBuildTime = (date: Date): string => {
    const chinaTime = new Date(date.getTime() + 8 * 60 * 60 * 1000);
    return `${chinaTime.toISOString().slice(0, 19)}+08:00`;
};

// https://vite.dev/config/
export default defineConfig(({ mode }) => {
    // dev server 的 /app 代理目标写在 .env.[mode] 的 VITE_API_PROXY_TARGET 里，
    // 三个环境各自维护：development → 本地后端，test / production → 对应环境 API 域名
    const env = loadEnv(mode, __dirname, "VITE_");
    const apiProxyTarget = env.VITE_API_PROXY_TARGET;
    if (!apiProxyTarget) {
        // eslint-disable-next-line no-console
        console.warn(`[vite] .env.${mode} 未配置 VITE_API_PROXY_TARGET，/app 回退到本地后端`);
    }

    const buildTime = formatBuildTime(new Date());

    return {
        define: {
            __APP_VERSION__: JSON.stringify(readAppVersion()),
            __APP_COMMIT__: JSON.stringify(readGitShortHash()),
            __APP_BUILD_TIME__: JSON.stringify(buildTime),
        },
        resolve: {
            alias: {
                "@": path.resolve(__dirname, "./src"),
            },
        },
        server: {
            port: 5183,
            proxy: {
                "/app": {
                    target: apiProxyTarget || "http://localhost:9528",
                    changeOrigin: true,
                },
            },
            // 监听 public 目录的变化，自动刷新浏览器
            watch: {
                ignored: ["!**/public/**"],
            },
        },
        plugins: [
            svgLoader(),
            vue(),
            tailwindcss(),
            Components({
                resolvers: [VantResolver({ importStyle: false })],
                dts: true, // 自动生成 components.d.ts
                // 排除自定义组件目录，只扫描 Vant 组件
                dirs: [], // 不扫描任何本地目录
            }),
            pages({
                dirs: "src/pages", // 页面目录
                extensions: ["vue"], // 支持的文件扩展名
                importMode: "async", // 异步加载模式
                routeBlockLang: "yaml", // 路由块语言
            }),
            VitePWA({
                // prompt：发现新版本时由 utils/pwa.ts 弹窗征求用户，避免传输中途被静默刷新
                registerType: "prompt",
                // 注册逻辑写在 main.ts（virtual:pwa-register），关掉自动注入
                injectRegister: false,
                includeAssets: ["favicon.svg", "apple-touch-icon.png"],
                manifest: {
                    id: "/",
                    name: "Rust Web Template - Rust + Vue 全栈业务模板",
                    short_name: "Rust Web Template",
                    description: "Rust + Vue 全栈业务模板：开箱即用的账号体系、RBAC 权限、系统配置与审计日志。",
                    lang: "zh-CN",
                    display: "standalone",
                    // 主屏幕图标冷启动直接进工作台；未登录时路由守卫会跳登录页。
                    // id 保持 "/" 不变，避免被识别成新应用（改动只影响新装，旧图标需删除后重新添加）
                    start_url: "/dashboard",
                    theme_color: "#2563EB",
                    background_color: "#FFFFFF",
                    icons: [
                        { src: "/pwa-192x192.png", sizes: "192x192", type: "image/png" },
                        { src: "/pwa-512x512.png", sizes: "512x512", type: "image/png" },
                        {
                            src: "/pwa-512x512-maskable.png",
                            sizes: "512x512",
                            type: "image/png",
                            purpose: "maskable",
                        },
                    ],
                },
                workbox: {
                    // 预缓存全部构建产物；导航请求离线回退到 index.html，
                    // /app 接口是 XHR（非导航），不会被回退缓存接管
                    globPatterns: ["**/*.{js,css,html,svg,png,txt,woff2}"],
                    navigateFallback: "index.html",
                    maximumFileSizeToCacheInBytes: 4 * 1024 * 1024,
                },
            }),
        ],
    };
});
