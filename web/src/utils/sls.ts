/**
 * 阿里云 SLS WebTracking 上报（前端日志 → rust-web-template/rust-web-template-web）
 *
 * 走 logstore 的 WebTracking 匿名写入接口，浏览器直接 POST /track，无需签名；
 * 前提是该 Logstore 开启了 WebTracking 且建好全文/字段索引。
 * 开关即配置：.env 里没配 VITE_SLS_BASE_URL / VITE_SLS_LOGSTORE 就整条静默关闭，
 * 因此 dev（.env.development 不配置）不启用，test/prod 构建才上报。
 * 上报是 fire-and-forget：失败静默吞掉，绝不能让日志本身影响页面。
 * 用法：import { slsLog } from "@/utils/sls"; slsLog("js-error", { msg, level });
 */

type SlsLogFields = Record<string, string | number | boolean | null | undefined>;

const baseUrl = import.meta.env.VITE_SLS_BASE_URL;
const logstore = import.meta.env.VITE_SLS_LOGSTORE;

export function isSlsEnabled(): boolean {
    return !!baseUrl && !!logstore;
}

/** SLS 的 __logs__ 值必须是字符串，这里统一转一遍，null/undefined 直接丢弃 */
function normalizeFields(fields: SlsLogFields): Record<string, string> {
    const out: Record<string, string> = {};
    Object.entries(fields).forEach(([key, value]) => {
        if (value === null || value === undefined) return;
        out[key] = typeof value === "string" ? value : String(value);
    });
    return out;
}

function commonFields(): SlsLogFields {
    return {
        env: import.meta.env.MODE,
        page: location.href,
        ua: navigator.userAgent,
        ts: Date.now(),
    };
}

async function post(topic: string, logs: SlsLogFields[]): Promise<boolean> {
    if (!isSlsEnabled() || logs.length === 0) return false;
    // 不传 __source__：WebTracking 缺省会记录请求端 IP，比写死 "web" 有用得多
    const body = JSON.stringify({
        __logs__: logs.map(item => normalizeFields({ ...commonFields(), ...item })),
        __topic__: topic,
    });
    try {
        const resp = await fetch(`${baseUrl}/logstores/${logstore}/track`, {
            method: "POST",
            headers: {
                "Content-Type": "application/json",
                "x-log-apiversion": "0.6.0",
                "x-log-bodyrawsize": String(body.length),
            },
            body,
            keepalive: true,
        });
        return resp.ok;
    } catch {
        // 网络失败/被拦截都不影响业务，日志必须绝对静默
        return false;
    }
}

export interface SlsLogOptions {
    /** 同一签名在该时间窗内只发一条（其余静默丢弃），防错误风暴打爆 logstore */
    throttleMs?: number;
}

const recentSignatures = new Map<string, number>();

function signatureOf(topic: string, fields: SlsLogFields): string {
    return [
        topic,
        fields.level ?? "",
        fields.api ?? fields.component ?? fields.route ?? "",
        fields.code ?? "",
        fields.msg ?? "",
    ].join("|");
}

function throttled(topic: string, fields: SlsLogFields, throttleMs: number): boolean {
    const now = Date.now();
    // 顺手清掉过期项，防止长时间挂着的会话里 Map 无限膨胀
    if (recentSignatures.size > 200) {
        Array.from(recentSignatures.entries()).forEach(([key, at]) => {
            if (now - at > 10 * 60 * 1000) recentSignatures.delete(key);
        });
    }
    const key = signatureOf(topic, fields);
    const last = recentSignatures.get(key);
    if (last !== undefined && now - last < throttleMs) return true;
    recentSignatures.set(key, now);
    return false;
}

/** 单条上报；topic 用作日志域（js-error / api-error / chunk-error / api-slow / …） */
export function slsLog(topic: string, fields: SlsLogFields = {}, opts: SlsLogOptions = {}): Promise<boolean> {
    const { throttleMs = 0 } = opts;
    if (throttleMs > 0 && throttled(topic, fields, throttleMs)) {
        return Promise.resolve(false);
    }
    return post(topic, [fields]);
}

/** 未知异常的短摘要：Error 名 + message + 前几帧栈，统一截断防超长 body */
export function slsBriefError(error: unknown, maxLen = 600): string {
    let text: string;
    if (error instanceof Error) {
        const frames = (error.stack ?? "").split("\n").slice(1, 4).join("\n");
        text = frames ? `${error.name}: ${error.message}\n${frames}` : `${error.name}: ${error.message}`;
    } else if (typeof error === "string") {
        text = error;
    } else {
        try {
            text = JSON.stringify(error) ?? String(error);
        } catch {
            text = String(error);
        }
    }
    return text.length > maxLen ? `${text.slice(0, maxLen)}…` : text;
}

/** 批量上报（多条一次请求） */
export function slsLogBatch(topic: string, logs: SlsLogFields[]): Promise<boolean> {
    return post(topic, logs);
}
