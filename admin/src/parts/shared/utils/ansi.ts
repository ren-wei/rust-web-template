/**
 * ANSI SGR 转义解析
 *
 * 后端返回的是 journal 里的原始日志字节（tracing 写日志时带颜色序列），
 * 这里把它切成「文本 + 样式类名」的片段交给模板渲染；
 * 只输出类名与文本，不拼 HTML，避免日志内容被当成标记注入。
 */

/** ANSI 转义起始字符 */
const ESC = "\u001b";

/** 一段文本及其需要附加的样式类名 */
export interface AnsiSegment {
    text: string;
    /** Tailwind 类名；空串表示沿用外层颜色 */
    className: string;
}

/** 30..=37 / 90..=97 前景色（深色底上调过亮度） */
const FOREGROUND: Record<number, string> = {
    30: "text-slate-500",
    31: "text-red-400",
    32: "text-green-400",
    33: "text-yellow-300",
    34: "text-blue-400",
    35: "text-fuchsia-400",
    36: "text-cyan-300",
    37: "text-white",
    90: "text-slate-400",
    91: "text-red-300",
    92: "text-green-300",
    93: "text-yellow-200",
    94: "text-blue-300",
    95: "text-fuchsia-300",
    96: "text-cyan-200",
    97: "text-white",
};

/** 40..=47 / 100..=107 背景色 */
const BACKGROUND: Record<number, string> = {
    40: "bg-slate-700",
    41: "bg-red-900",
    42: "bg-green-900",
    43: "bg-yellow-800",
    44: "bg-blue-900",
    45: "bg-fuchsia-900",
    46: "bg-cyan-900",
    47: "bg-slate-200",
    100: "bg-slate-600",
    101: "bg-red-800",
    102: "bg-green-800",
    103: "bg-yellow-700",
    104: "bg-blue-800",
    105: "bg-fuchsia-800",
    106: "bg-cyan-800",
    107: "bg-white",
};

/** 白底（47 / 107）需要把默认前景换成深色，否则浅色文字看不清 */
const LIGHT_BACKGROUND = [47, 107];

interface AnsiStyle {
    fg?: string;
    bg?: string;
    lightBg: boolean;
    bold: boolean;
    dim: boolean;
    italic: boolean;
    underline: boolean;
    strike: boolean;
}

interface Escape {
    /** 序列结束后的下标 */
    next: number;
    /** SGR 参数，仅 `ESC [ … m` 有值 */
    params?: string;
}

/** 文本里是否含 ANSI 转义 */
export function hasAnsi(text: string): boolean {
    return text.includes(ESC);
}

/** 解析日志正文为带样式的片段；未知/未闭合的转义序列一律丢弃 */
export function parseAnsi(text: string): AnsiSegment[] {
    if (text === "") return [];
    if (!hasAnsi(text)) return [{ text, className: "" }];

    const segments: AnsiSegment[] = [];
    const style = createStyle();
    let plainStart = 0;
    let cursor = 0;

    while (cursor < text.length) {
        if (text[cursor] !== ESC) {
            cursor += 1;
            continue;
        }

        if (cursor > plainStart) {
            segments.push({ text: text.slice(plainStart, cursor), className: classOf(style) });
        }

        const escape = readEscape(text, cursor);
        if (escape.params !== undefined) applySgr(style, escape.params);
        cursor = escape.next;
        plainStart = escape.next;
    }

    if (plainStart < text.length) {
        segments.push({ text: text.slice(plainStart), className: classOf(style) });
    }

    return segments;
}

/** 去掉转义序列，得到可检索的纯文本（下载导出用） */
export function stripAnsi(text: string): string {
    if (!hasAnsi(text)) return text;
    return parseAnsi(text)
        .map((segment) => segment.text)
        .join("");
}

function createStyle(): AnsiStyle {
    return {
        lightBg: false,
        bold: false,
        dim: false,
        italic: false,
        underline: false,
        strike: false,
    };
}

function classOf(style: AnsiStyle): string {
    const classes: string[] = [];
    if (style.bold) classes.push("font-bold");
    if (style.dim) classes.push("opacity-60");
    if (style.italic) classes.push("italic");
    if (style.underline) classes.push("underline");
    if (style.strike) classes.push("line-through");
    if (style.fg) classes.push(style.fg);
    else if (style.lightBg) classes.push("text-slate-900");
    if (style.bg) classes.push(style.bg);
    return classes.join(" ");
}

/** 读取 `start` 处的转义序列；未闭合时丢弃到文本末尾 */
function readEscape(text: string, start: number): Escape {
    const second = text[start + 1];

    if (second === "[") {
        // CSI：参数字节之后是 0x40..=0x7e 的终止字节
        let cursor = start + 2;
        while (cursor < text.length) {
            const code = text.charCodeAt(cursor);
            if (code >= 0x40 && code <= 0x7e) {
                return {
                    next: cursor + 1,
                    params: text[cursor] === "m" ? text.slice(start + 2, cursor) : undefined,
                };
            }
            cursor += 1;
        }
        return { next: text.length };
    }

    if (second === "]") {
        // OSC：以 BEL 或 ESC \ 结束
        let cursor = start + 2;
        while (cursor < text.length) {
            if (text[cursor] === "\u0007") return { next: cursor + 1 };
            if (text[cursor] === ESC && text[cursor + 1] === "\\") return { next: cursor + 2 };
            cursor += 1;
        }
        return { next: text.length };
    }

    // 其余转义（含 ESC 单字符）整体吃掉
    return { next: Math.min(start + 2, text.length) };
}

/** 应用 SGR 参数；不认识的参数忽略（不落进正文） */
function applySgr(style: AnsiStyle, params: string): void {
    const codes = params === "" ? [0] : params.split(";").map((part) => Number(part) || 0);

    for (let index = 0; index < codes.length; index += 1) {
        const code = codes[index];
        switch (code) {
            case 0:
                Object.assign(style, createStyle());
                break;
            case 1:
                style.bold = true;
                break;
            case 2:
                style.dim = true;
                break;
            case 3:
                style.italic = true;
                break;
            case 4:
                style.underline = true;
                break;
            case 9:
                style.strike = true;
                break;
            case 22:
                style.bold = false;
                style.dim = false;
                break;
            case 23:
                style.italic = false;
                break;
            case 24:
                style.underline = false;
                break;
            case 29:
                style.strike = false;
                break;
            case 39:
                style.fg = undefined;
                break;
            case 49:
                style.bg = undefined;
                style.lightBg = false;
                break;
            case 38:
            case 48: {
                // 256 色 / 真彩色：跳过子参数，不参与渲染
                const mode = codes[index + 1];
                index += mode === 5 ? 2 : mode === 2 ? 4 : 1;
                break;
            }
            default:
                if (code in FOREGROUND) style.fg = FOREGROUND[code];
                if (code in BACKGROUND) {
                    style.bg = BACKGROUND[code];
                    style.lightBg = LIGHT_BACKGROUND.includes(code);
                }
        }
    }
}
