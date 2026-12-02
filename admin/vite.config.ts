import { defineConfig, loadEnv } from "vite";
import vue from "@vitejs/plugin-vue";
import Components from "unplugin-vue-components/vite";
import { NaiveUiResolver } from "unplugin-vue-components/resolvers";
import tailwindcss from "@tailwindcss/vite";
import path from "path";
import fs from "node:fs";
import { execFileSync } from "node:child_process";

/**
 * 版本号取仓库根 Cargo.toml 的 workspace 版本，与前台站保持同一来源
 * （独立拷贝出 admin 目录构建时读不到，退回 0.0.0）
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

export default defineConfig(({ mode }) => {
    // 环境差异写在 .env.[mode] 里：VITE_API_PROXY_TARGET 是 dev server 的接口代理目标，
    // VITE_WEB_BASE_URL 是「返回官网」指向的主域前台站。
    const env = loadEnv(mode, __dirname, "VITE_");
    const apiProxyTarget = env.VITE_API_PROXY_TARGET;
    if (!apiProxyTarget) {
        // eslint-disable-next-line no-console
        console.warn(`[vite] .env.${mode} 未配置 VITE_API_PROXY_TARGET，/admin 回退到本地后端`);
    }
    if (!env.VITE_WEB_BASE_URL) {
        // eslint-disable-next-line no-console
        console.warn(`[vite] .env.${mode} 未配置 VITE_WEB_BASE_URL，「返回官网」将回退到生产主域`);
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
            port: 5193,
            proxy: {
                "/admin": {
                    target: apiProxyTarget || "http://localhost:9528",
                    changeOrigin: true,
                },
            },
            watch: {
                ignored: ["!**/public/**"],
            },
        },
        plugins: [
            vue(),
            tailwindcss(),
            Components({
                resolvers: [NaiveUiResolver()],
                dts: true,
                dirs: [],
            }),
        ],
    };
});
