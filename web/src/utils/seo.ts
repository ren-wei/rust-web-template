import type { RouteLocationNormalized } from "vue-router";

const SITE_NAME = "Rust Web Template";
const DEFAULT_DESCRIPTION = "Rust + Vue 全栈业务模板：开箱即用的账号体系、RBAC 权限、系统配置与审计日志。";

interface PageSeo {
    title: string;
    description: string;
    indexable: boolean;
}

function pagesSeo(path: string): PageSeo {
    if (path === "/") {
        return {
            title: `${SITE_NAME} - Rust + Vue 全栈业务模板`,
            description: DEFAULT_DESCRIPTION,
            indexable: true,
        };
    }
    // 新增公开页（帮助中心、法律条款等）时在这里补一条；工作台与登录页统一走下面的 noindex 分支
    return {
        title: `${SITE_NAME} 工作台`,
        description: DEFAULT_DESCRIPTION,
        indexable: false,
    };
}

function upsertMeta(name: string, content: string) {
    let element = document.head.querySelector<HTMLMetaElement>(`meta[name="${name}"]`);
    if (!element) {
        element = document.createElement("meta");
        element.name = name;
        document.head.appendChild(element);
    }
    element.content = content;
}

function upsertCanonical(href: string | null) {
    let element = document.head.querySelector<HTMLLinkElement>('link[rel="canonical"]');
    if (!href) {
        element?.remove();
        return;
    }
    if (!element) {
        element = document.createElement("link");
        element.rel = "canonical";
        document.head.appendChild(element);
    }
    element.href = href;
}

/**
 * 主域同时承载官网、公开页和工作台：
 * 只有公开页允许收录，工作台与登录页一律 noindex，canonical 只保留公开页。
 */
export function applyRouteSeo(to: RouteLocationNormalized) {
    const seo = pagesSeo(to.path);
    document.title = seo.title;
    upsertMeta("description", seo.description);
    upsertMeta("robots", seo.indexable ? "index, follow" : "noindex, nofollow");
    upsertCanonical(
        seo.indexable
            ? `${window.location.origin}${to.path}`
            : null,
    );
}
