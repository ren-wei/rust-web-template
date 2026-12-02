import { createRouter, createWebHistory } from "vue-router";
import { useAuthStore } from "@/stores/auth";
import AdminLayout from "@/parts/layout/layout.vue";

interface AdminPageRoute {
    name: string;
    path: string;
    title: string;
    group: string;
    component: () => Promise<unknown>;
}

/**
 * 后台页面清单（去掉 admin 前缀后的顶层路径）
 * 按产品文档中的导航分组组织：overview / system / business / settings / audit
 */
const adminPages: AdminPageRoute[] = [
    // 系统概览
    { name: "dashboard", path: "", title: "概览看板", group: "系统概览", component: () => import("@/pages/dashboard/index.vue") },
    // 系统管理
    { name: "system-user", path: "system/user", title: "系统账号", group: "系统管理", component: () => import("@/pages/system/user.vue") },
    { name: "system-role", path: "system/role", title: "角色管理", group: "系统管理", component: () => import("@/pages/system/role.vue") },
    { name: "system-route", path: "system/route", title: "菜单/路由管理", group: "系统管理", component: () => import("@/pages/system/route.vue") },
    { name: "system-api-endpoint", path: "system/api-endpoint", title: "接口权限", group: "系统管理", component: () => import("@/pages/system/api-endpoint.vue") },
    { name: "system-domain", path: "system/domain", title: "域管理", group: "系统管理", component: () => import("@/pages/system/domain.vue") },
    { name: "system-organization", path: "system/organization", title: "组织管理", group: "系统管理", component: () => import("@/pages/system/organization.vue") },
    { name: "system-access-key", path: "system/access-key", title: "访问密钥", group: "系统管理", component: () => import("@/pages/system/access-key.vue") },
    // 平台用户（tb_user：前台注册账号的后台运营视角）
    { name: "business-users", path: "business/users", title: "用户管理", group: "平台用户", component: () => import("@/pages/business/customers.vue") },
    // 系统设置
    { name: "settings-system", path: "settings/system", title: "系统配置", group: "系统设置", component: () => import("@/pages/settings/system.vue") },
    // 审计
    { name: "audit-login-log", path: "audit/login-log", title: "登录日志", group: "审计", component: () => import("@/pages/audit/login-log.vue") },
    { name: "audit-operation-log", path: "audit/operation-log", title: "操作日志", group: "审计", component: () => import("@/pages/audit/operation-log.vue") },
    { name: "audit-system-log", path: "audit/system-log", title: "系统日志", group: "审计", component: () => import("@/pages/audit/system-log.vue") },
];


const routes = [{
    path: "/",
    component: AdminLayout,
    children: adminPages.map((item) => ({
        name: item.name,
        path: item.path,
        component: item.component as never,
        meta: { title: item.title, group: item.group, requiresAuth: true },
    })),
}, {
    name: "login",
    path: "/login",
    component: () => import("@/pages/auth/login-admin.vue"),
    meta: { title: "登录" },
}, {
    name: "not-found",
    path: "/:pathMatch(.*)*",
    component: () => import("@/pages/not-found.vue"),
    meta: { title: "页面不存在" },
}];

const router = createRouter({
    history: createWebHistory(),
    routes,
});

router.beforeEach((to) => {
    const auth = useAuthStore();
    const authed = auth.isLoggedIn() && auth.isAdminSession();

    if (to.path === "/login") {
        return authed ? "/" : true;
    }

    const requiresAuth = to.matched.some((record) => record.meta.requiresAuth);
    if (requiresAuth && !authed) {
        return { path: "/login", query: { redirect: to.fullPath }};
    }

    return true;
});

export default router;
