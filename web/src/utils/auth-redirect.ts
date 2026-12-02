/** 前台用户认证页路径（登录 / 注册与重置密码都在 `/auth` 下） */
export const AUTH_LOGIN_PATH = "/auth/login";
export const AUTH_RESET_PASSWORD_PATH = "/auth/reset-password";

/** 认证页路径判断 */
export function isAuthPath(value: string): boolean {
    return value === "/auth"
        || value.startsWith("/auth/")
        || value.startsWith("/auth?")
        || value.startsWith("/auth#");
}

/**
 * 只接受站内绝对路径，拒绝协议相对地址与登录页自身。
 *
 * 邮件里的链接会先经过登录页，登录后必须回到原页面；这个值来自 URL，
 * 不能信任它跳到站外或形成登录页循环。
 */
export function safeAuthRedirect(value: unknown): string | null {
    if (typeof value !== "string") {
        return null;
    }

    if (!value.startsWith("/") || value.startsWith("//") || value.startsWith("/\\")) {
        return null;
    }

    if (isAuthPath(value)) {
        return null;
    }

    return value;
}

/** 给认证页拼上回跳参数（已经是认证页时不再嵌套） */
export function authUrlWithRedirect(
    redirect: string | null,
    basePath = AUTH_LOGIN_PATH,
): string {
    const safe = safeAuthRedirect(redirect);
    return safe ? `${basePath}?redirect=${encodeURIComponent(safe)}` : basePath;
}
