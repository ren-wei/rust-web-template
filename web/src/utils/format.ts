import dayjs from "dayjs";

/** 文件大小（二进制单位，保留一位小数） */
export function formatFileSize(bytes: number): string {
    if (bytes < 1024) return `${bytes} B`;
    if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(bytes >= 100 * 1024 ? 0 : 1)} KB`;
    if (bytes < 1024 * 1024 * 1024) return `${(bytes / (1024 * 1024)).toFixed(1)} MB`;
    return `${(bytes / (1024 * 1024 * 1024)).toFixed(1)} GB`;
}

/** 距离现在的时间（相对时间，用于列表与详情的「xx 前」） */
export function formatPastTime(time: number) {
    const now = dayjs();
    const past = dayjs(time);
    const diff = now.valueOf() - past.valueOf();
    const minutes = Math.floor(diff / 1000 / 60);
    if (minutes < 1) return "刚刚";
    if (minutes < 60) return `${minutes} 分钟前`;
    const hours = Math.floor(minutes / 60);
    if (hours < 24) return `${hours} 小时前`;
    const day = Math.floor(hours / 24);
    if (day < 31) return `${day} 天前`;
    const month = now.diff(past, "month");
    if (month < 12) return `${month} 个月前`;
    return `${now.diff(past, "year")} 年前`;
}
