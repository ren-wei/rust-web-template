<script setup lang="ts">
import { NButton, NCard, NInput, NSelect, NSpace, NSwitch, NTag } from "naive-ui";
import { computed, nextTick, onBeforeUnmount, onMounted, ref } from "vue";
import { SystemLogApi } from "api-doc";
import PageHeader from "@/parts/shared/components/page-header.vue";
import { fmtTime } from "@/parts/shared/utils/format";
import { downloadBlob } from "@/parts/shared/utils/download";
import { hasAnsi, parseAnsi, stripAnsi, type AnsiSegment } from "@/parts/shared/utils/ansi";

type LogEntry = SystemLogApi.SystemLogEntry;

/** 自动刷新间隔（毫秒） */
const REFRESH_INTERVAL = 5000;
/** 页面最多保留的日志条数，避免长时间跟随把内存撑满 */
const MAX_BUFFER = 2000;

// tracing 没有 NOTICE 级别；5 只可能来自 journal 外部单元，不提供筛选项
const priorityOptions = [
    { label: "ERROR 及以上", value: 3 },
    { label: "WARNING 及以上", value: 4 },
    { label: "INFO 及以上", value: 6 },
    { label: "DEBUG（全部）", value: 7 },
];

const sinceOptions = [
    { label: "最近 15 分钟", value: "-15m" },
    { label: "最近 1 小时", value: "-1h" },
    { label: "最近 6 小时", value: "-6h" },
    { label: "最近 24 小时", value: "-24h" },
    { label: "最近 7 天", value: "-7d" },
    { label: "今天", value: "today" },
];

const lineOptions = [100, 200, 500, 1000].map((value) => ({
    label: `${value} 行`,
    value,
}));

/** 默认正文颜色 */
const DEFAULT_CLASS = "text-white";
/** 级别 → 文本颜色，用于正文没带 ANSI 颜色的行（带颜色的行按原文渲染） */
const levelClass: Record<string, string> = {
    EMERG: "text-red-400",
    ALERT: "text-red-400",
    CRIT: "text-red-400",
    ERROR: "text-red-400",
    WARNING: "text-amber-300",
};

const loading = ref(false);
const entries = ref<LogEntry[]>([]);
const unitOptions = ref<{ label: string; value: string }[]>([]);
const unit = ref<string | null>(null);
const priority = ref(4);
const since = ref("-1h");
const lines = ref(200);
const keyword = ref("");
/** 实际执行查询时使用的关键词，避免输入框未提交时影响旧结果的高亮/增量查询 */
const activeKeyword = ref("");
const hasMore = ref(false);
const autoRefresh = ref(true);
const follow = ref(true);
const logBox = ref<HTMLElement | null>(null);

interface RenderedSegment extends AnsiSegment {
    /** 是否为搜索命中的片段 */
    highlight: boolean;
}

/** 把搜索词编译成高亮正则；PCRE 合法但 JS 不支持时退化为字面量匹配 */
function createHighlightPattern(value: string): RegExp | null {
    const text = value.trim();
    if (!text) return null;

    try {
        return new RegExp(text, "g");
    } catch {
        const escaped = text.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
        return new RegExp(escaped, "g");
    }
}

/** 在不破坏 ANSI 样式片段的前提下，把命中关键词的文本切出来 */
function highlightSegments(segments: AnsiSegment[], pattern: RegExp | null): RenderedSegment[] {
    if (!pattern) return segments.map((segment) => ({ ...segment, highlight: false }));

    return segments.flatMap((segment) => {
        const parts: RenderedSegment[] = [];
        let last = 0;
        pattern.lastIndex = 0;

        for (const match of segment.text.matchAll(pattern)) {
            // 零宽匹配没有可高亮的文本，直接跳过
            if (match[0].length === 0) continue;

            const index = match.index ?? 0;
            if (index > last) {
                parts.push({
                    text: segment.text.slice(last, index),
                    className: segment.className,
                    highlight: false,
                });
            }
            parts.push({
                text: match[0],
                className: segment.className,
                highlight: true,
            });
            last = index + match[0].length;
        }

        if (last < segment.text.length) {
            parts.push({
                text: segment.text.slice(last),
                className: segment.className,
                highlight: false,
            });
        }
        return parts;
    });
}

/** 日志行 + 解析好的正文片段 */
const renderedEntries = computed(() => {
    const pattern = createHighlightPattern(activeKeyword.value);
    return entries.value.map((entry) => ({
        entry,
        segments: highlightSegments(parseAnsi(entry.message), pattern),
    }));
});

/** 行颜色：正文自带转义时交给转义渲染，否则按级别着色 */
function rowClass(entry: LogEntry): string {
    if (hasAnsi(entry.message)) return DEFAULT_CLASS;
    return levelClass[entry.level] ?? DEFAULT_CLASS;
}

/** 增量游标：只有整表查询成功后才更新，避免刷新失败后丢位置 */
let cursor: string | undefined;
let timer: number | undefined;

function buildQuery(withCursor: boolean): SystemLogApi.SystemLogQuery {
    return {
        unit: unit.value ?? undefined,
        priority: priority.value,
        since: since.value || undefined,
        lines: lines.value,
        keyword: activeKeyword.value || undefined,
        cursor: withCursor ? cursor : undefined,
    };
}

function scrollToBottom() {
    if (!follow.value) return;
    const box = logBox.value;
    if (box) box.scrollTop = box.scrollHeight;
}

function formatLine(entry: LogEntry): string {
    const pid = entry.pid ? `#${entry.pid}` : "";
    const message = stripAnsi(entry.message);
    return `${fmtTime(entry.timestamp)} [${entry.level}] [${entry.unit}${pid}] ${message}`;
}

async function reload() {
    loading.value = true;
    try {
        const res = await SystemLogApi.listSystemLogs(buildQuery(false));
        entries.value = res.entries;
        cursor = res.cursor;
        hasMore.value = res.hasMore;
        unitOptions.value = (res.availableUnits ?? []).map((item) => ({ label: item, value: item }));
        unit.value = res.unit || unit.value;
        await nextTick();
        scrollToBottom();
    } catch {
        // 拦截器已提示
    } finally {
        loading.value = false;
    }
}

async function refresh() {
    if (!cursor) {
        await reload();
        return;
    }
    try {
        const res = await SystemLogApi.listSystemLogs(buildQuery(true));
        cursor = res.cursor ?? cursor;
        hasMore.value = res.hasMore;
        if (res.entries.length === 0) return;
        entries.value = [...entries.value, ...res.entries].slice(-MAX_BUFFER);
        await nextTick();
        scrollToBottom();
    } catch {
        // 连续失败时停下轮询，避免持续弹错
        autoRefresh.value = false;
    }
}

function handleSearch() {
    cursor = undefined;
    activeKeyword.value = keyword.value.trim();
    reload();
}

function handleReset() {
    unit.value = null;
    priority.value = 4;
    since.value = "-1h";
    lines.value = 200;
    keyword.value = "";
    activeKeyword.value = "";
    handleSearch();
}

function handleDownload() {
    if (entries.value.length === 0) {
        window.$message?.info("暂无可下载的日志");
        return;
    }
    const text = entries.value.map(formatLine).join("\n");
    downloadBlob(new Blob([text], { type: "text/plain;charset=utf-8" }), `system-log-${Date.now()}.log`);
}

onMounted(async () => {
    await reload();
    timer = window.setInterval(() => {
        if (document.hidden || !autoRefresh.value) return;
        refresh();
    }, REFRESH_INTERVAL);
});

onBeforeUnmount(() => {
    if (timer !== undefined) window.clearInterval(timer);
});
</script>

<template>
    <NCard>
        <PageHeader
            title="系统日志"
            desc="读取服务器 systemd journal（journalctl），只读且限定在配置白名单内的服务单元；日志已做脱敏，仍可能包含业务信息，请勿外传。"
        >
            <template #actions>
                <NSpace align="center">
                    <NSelect
                        v-model:value="unit"
                        :options="unitOptions"
                        placeholder="服务单元"
                        clearable
                        style="width: 210px"
                        @update:value="handleSearch"
                    />
                    <NSelect
                        v-model:value="priority"
                        :options="priorityOptions"
                        style="width: 160px"
                        @update:value="handleSearch"
                    />
                    <NSelect
                        v-model:value="since"
                        :options="sinceOptions"
                        style="width: 140px"
                        @update:value="handleSearch"
                    />
                    <NInput
                        v-model:value="keyword"
                        placeholder="关键词（支持正则）"
                        clearable
                        style="width: 190px"
                        @keyup.enter="handleSearch"
                        @clear="handleSearch"
                    />
                    <NButton @click="handleSearch">查询</NButton>
                    <NButton @click="handleReset">重置</NButton>
                </NSpace>
            </template>
        </PageHeader>

        <div class="mb-2 flex flex-wrap items-center gap-x-4 gap-y-2 text-[13px] text-[#8a8f99]">
            <div class="flex items-center gap-2">
                <span>自动刷新</span>
                <NSwitch v-model:value="autoRefresh" size="small" />
            </div>
            <div class="flex items-center gap-2">
                <span>跟随最新</span>
                <NSwitch v-model:value="follow" size="small" @update:value="scrollToBottom" />
            </div>
            <NSelect v-model:value="lines" :options="lineOptions" size="small" style="width: 110px" />
            <NButton size="small" :loading="loading" @click="handleSearch">刷新</NButton>
            <NButton size="small" @click="entries = []">清屏</NButton>
            <NButton size="small" type="primary" @click="handleDownload">下载</NButton>
            <span>已加载 {{ entries.length }} 条{{ hasMore ? "（已达行数上限，可能还有更多）" : "" }}</span>
        </div>

        <div
            ref="logBox"
            class="h-[560px] overflow-auto rounded-md bg-[#181a20] p-3 font-mono text-xs leading-relaxed"
        >
            <p v-if="entries.length === 0" class="py-8 text-center text-slate-500">
                {{ loading ? "加载中…" : "暂无日志，可调整级别或时间范围后重试" }}
            </p>
            <div
                v-for="item in renderedEntries"
                :key="item.entry.cursor"
                :title="`${fmtTime(item.entry.timestamp)} · ${item.entry.unit}${item.entry.pid ? `#${item.entry.pid}` : ''}`"
                class="flex gap-x-2 border-b border-white/5 py-1 last:border-b-0"
                :class="rowClass(item.entry)"
            >
                <span class="min-w-0 flex-1 whitespace-pre-wrap break-all">
                    <span
                        v-for="(segment, index) in item.segments"
                        :key="index"
                        :class="segment.className"
                    >
                        <mark
                            v-if="segment.highlight"
                            class="rounded bg-amber-400 px-0.5 text-slate-950"
                        >{{ segment.text }}</mark>
                        <template v-else>{{ segment.text }}</template>
                    </span>
                </span>
                <NTag v-if="item.entry.truncated" size="tiny" :bordered="false" type="warning">已截断</NTag>
            </div>
        </div>
    </NCard>
</template>
