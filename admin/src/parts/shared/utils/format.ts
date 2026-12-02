/** 将秒/毫秒时间戳格式化为本地时间字符串 */
export function fmtTime(value?: number | string | null, withSeconds = true): string {
    if (value === undefined || value === null || value === "") return "-";
    let num = typeof value === "string" ? Number(value) : value;
    if (!Number.isFinite(num)) return String(value);
    if (num < 1e12) num *= 1000; // 兼容秒级时间戳
    const date = new Date(num);
    if (Number.isNaN(date.getTime())) return "-";
    const pad = (n: number) => String(n).padStart(2, "0");
    const base = `${date.getFullYear()}-${pad(date.getMonth() + 1)}-${pad(date.getDate())} ${pad(date.getHours())}:${pad(date.getMinutes())}`;
    return withSeconds ? `${base}:${pad(date.getSeconds())}` : base;
}

/** 字节数格式化 */
export function fmtSize(bytes?: number | null): string {
    if (bytes === undefined || bytes === null || Number.isNaN(bytes) || bytes < 0) return "-";
    if (bytes === 0) return "0 B";
    const units = ["B", "KB", "MB", "GB", "TB", "PB"];
    const index = Math.min(
        Math.max(Math.floor(Math.log(bytes) / Math.log(1024)), 0),
        units.length - 1,
    );
    const value = bytes / 1024 ** index;
    return `${value >= 100 || index === 0 ? value.toFixed(0) : value.toFixed(2)} ${units[index]}`;
}

/** 毫秒耗时格式化 */
export function fmtDuration(ms?: number | null): string {
    if (ms === undefined || ms === null) return "-";
    if (ms < 1000) return `${ms} ms`;
    if (ms < 60_000) return `${(ms / 1000).toFixed(2)} s`;
    return `${Math.floor(ms / 60_000)}m ${Math.round((ms % 60_000) / 1000)}s`;
}

/** 数值千分位格式化 */
export function fmtNumber(value?: number | null, digits = 0): string {
    if (value === undefined || value === null || Number.isNaN(value)) return "-";
    return value.toLocaleString("zh-CN", {
        minimumFractionDigits: digits,
        maximumFractionDigits: digits,
    });
}

/**
 * 分 → 元（保留两位小数）
 *
 * 接口 / 库表 / 渠道的金额一律是**分**，展示前统一用这里换算；
 * 分是最小单位，除以 100 本身即精确值，**不需要四舍五入**。
 */
export function fmtYuan(fen?: number | null): string {
    if (fen === undefined || fen === null || Number.isNaN(fen)) return "0.00";
    return (fen / 100).toFixed(2);
}

/** 分 → 元（带 ¥ 符号） */
export function fmtYuanSymbol(fen?: number | null): string {
    return `¥${fmtYuan(fen)}`;
}
