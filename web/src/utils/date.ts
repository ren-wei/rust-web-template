/**
 * 日期格式化工具函数
 */

/**
 * 格式化时间戳为可读的日期时间字符串
 * @param timestamp 毫秒时间戳
 * @param format 格式化模板，默认为 'YYYY-MM-DD HH:mm:ss'
 * @returns 格式化后的日期字符串
 */
export function formatTimestamp(timestamp: number, format = "YYYY-MM-DD HH:mm:ss"): string {
    const date = new Date(timestamp);

    const year = date.getFullYear();
    const month = String(date.getMonth() + 1).padStart(2, "0");
    const day = String(date.getDate()).padStart(2, "0");
    const hours = String(date.getHours()).padStart(2, "0");
    const minutes = String(date.getMinutes()).padStart(2, "0");
    const seconds = String(date.getSeconds()).padStart(2, "0");

    return format
        .replace("YYYY", String(year))
        .replace("MM", month)
        .replace("DD", day)
        .replace("HH", hours)
        .replace("mm", minutes)
        .replace("ss", seconds);
}

/**
 * 格式化时间为相对时间（如：刚刚、5分钟前、2小时前等）
 * @param timestamp 毫秒时间戳
 * @returns 相对时间字符串
 */
export function formatRelativeTime(timestamp: number): string {
    const now = Date.now();
    const diff = now - timestamp;

    const seconds = Math.floor(diff / 1000);
    const minutes = Math.floor(seconds / 60);
    const hours = Math.floor(minutes / 60);
    const days = Math.floor(hours / 24);

    if (seconds < 60) {
        return "刚刚";
    } else if (minutes < 60) {
        return `${minutes}分钟前`;
    } else if (hours < 24) {
        return `${hours}小时前`;
    } else if (days < 30) {
        return `${days}天前`;
    } else {
        return formatTimestamp(timestamp, "YYYY-MM-DD");
    }
}

/**
 * 格式化过期时间
 * @param expireAt 过期时间戳（毫秒）
 * @returns 格式化后的过期时间字符串
 */
export function formatExpireAt(expireAt: number | null | undefined): string {
    if (!expireAt) {
        return "永久有效";
    }

    const now = Date.now();
    const diff = expireAt - now;

    if (diff <= 0) {
        return "已过期";
    }

    const days = Math.floor(diff / (1000 * 60 * 60 * 24));
    const hours = Math.floor((diff % (1000 * 60 * 60 * 24)) / (1000 * 60 * 60));

    if (days > 0) {
        return `${days}天${hours}小时后过期`;
    } else if (hours > 0) {
        return `${hours}小时后过期`;
    } else {
        const minutes = Math.floor((diff % (1000 * 60 * 60)) / (1000 * 60));
        return `${minutes}分钟后过期`;
    }
}
