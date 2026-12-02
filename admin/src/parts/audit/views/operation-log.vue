<script setup lang="ts">
import {
    NCard,
    NDataTable,
    NInput,
    NButton,
    NDatePicker,
    NSelect,
    NSpace,
    NPagination,
    NDrawer,
    NDrawerContent,
    NDescriptions,
    NDescriptionsItem,
    NTag,
    type DataTableColumns,
} from "naive-ui";
import { computed, h, onMounted, ref } from "vue";
import { OperationLogApi } from "api-doc";
import PageHeader from "@/parts/shared/components/page-header.vue";
import { fmtTime, fmtDuration } from "@/parts/shared/utils/format";
import { downloadBlob, fmtFilterTime } from "@/parts/shared/utils/download";
import { useIsMobile } from "@/composables/use-mobile";

type LogRow = OperationLogApi.SysOperationLogModel;
const isMobile = useIsMobile();

const loading = ref(false);
const exporting = ref(false);
const rows = ref<LogRow[]>([]);
const total = ref(0);
const page = ref(1);
const size = ref(10);
const keywords = ref("");
const username = ref("");
const method = ref<string | null>(null);
const range = ref<[number, number] | null>(null);
const drawerShow = ref(false);
const current = ref<LogRow | null>(null);

const methodOptions = ["POST", "PUT", "PATCH", "DELETE"].map((item) => ({
    label: item,
    value: item,
}));

function buildFilter(): OperationLogApi.OperationLogFilter {
    return {
        keywords: keywords.value || undefined,
        username: username.value || undefined,
        method: method.value ?? undefined,
        startTime: fmtFilterTime(range.value?.[0]),
        endTime: fmtFilterTime(range.value?.[1]),
    };
}

async function fetchLogs() {
    loading.value = true;
    try {
        const res = await OperationLogApi.getPaginatedOperationLogs({
            current: page.value,
            size: size.value,
            ...buildFilter(),
        });
        rows.value = res.records;
        total.value = res.total;
    } catch {
        // 拦截器已提示
    } finally {
        loading.value = false;
    }
}

function handleSearch() {
    page.value = 1;
    fetchLogs();
}

function handleReset() {
    keywords.value = "";
    username.value = "";
    method.value = null;
    range.value = null;
    handleSearch();
}

async function handleExport() {
    exporting.value = true;
    try {
        const blob = await OperationLogApi.exportOperationLogs({ ...buildFilter() });
        downloadBlob(blob, `operation-logs-${Date.now()}.csv`);
        window.$message?.success("导出已开始下载");
    } catch {
        window.$message?.error("导出失败");
    } finally {
        exporting.value = false;
    }
}

function openDetail(row: LogRow) {
    current.value = row;
    drawerShow.value = true;
}

function jsonText(value: unknown): string {
    if (value === undefined || value === null) return "-";
    if (typeof value === "string") return value;
    try {
        return JSON.stringify(value, null, 2);
    } catch {
        return String(value);
    }
}

const methodTypeMap: Record<string, "info" | "success" | "warning" | "error"> = {
    GET: "info",
    POST: "success",
    PUT: "warning",
    DELETE: "error",
    PATCH: "warning",
};

const columns = computed<DataTableColumns<LogRow>>(() => [
    { title: "时间", key: "startTime", width: 170, render: (row) => fmtTime(row.startTime) },
    { title: "操作人", key: "username", width: 110 },
    { title: "域", key: "domain", width: 90 },
    { title: "模块", key: "moduleName", width: 110, render: (row) => row.moduleName || "-" },
    { title: "描述", key: "description", width: 200, ellipsis: { tooltip: true }, render: (row) => row.description || "-" },
    {
        title: "方法",
        key: "method",
        width: 80,
        render: (row) =>
            h(
                NTag,
                { size: "small", type: methodTypeMap[row.method] ?? "default", bordered: false },
                { default: () => row.method },
            ),
    },
    { title: "URL", key: "url", ellipsis: { tooltip: true }},
    { title: "IP", key: "ip", width: 120 },
    { title: "耗时", key: "duration", width: 90, render: (row) => fmtDuration(row.duration) },
    {
        title: "操作",
        key: "actions",
        width: 90,
        fixed: "right",
        render: (row) =>
            h(
                NButton,
                { size: "small", quaternary: true, type: "info", onClick: () => openDetail(row) },
                { default: () => "详情" },
            ),
    },
]);

onMounted(fetchLogs);
</script>

<template>
    <NCard>
        <PageHeader title="操作日志" desc="后台写操作审计，支持按时间范围、操作人与方法筛选并导出 CSV。">
            <template #actions>
                <NSpace align="center">
                    <NDatePicker
                        v-model:value="range"
                        type="datetimerange"
                        clearable
                        style="width: 340px"
                        @update:value="handleSearch"
                    />
                    <NSelect
                        v-model:value="method"
                        :options="methodOptions"
                        placeholder="方法"
                        clearable
                        style="width: 110px"
                        @update:value="handleSearch"
                    />
                    <NInput
                        v-model:value="username"
                        placeholder="操作人"
                        clearable
                        style="width: 140px"
                        @keyup.enter="handleSearch"
                        @clear="handleSearch"
                    />
                    <NInput
                        v-model:value="keywords"
                        placeholder="搜索模块 / 描述 / URL"
                        clearable
                        style="width: 200px"
                        @keyup.enter="handleSearch"
                        @clear="handleSearch"
                    />
                    <NButton @click="handleSearch">查询</NButton>
                    <NButton @click="handleReset">重置</NButton>
                    <NButton type="primary" :loading="exporting" @click="handleExport">导出</NButton>
                </NSpace>
            </template>
        </PageHeader>

        <NDataTable
            :columns="columns"
            :data="rows"
            :loading="loading"
            :row-key="(row: LogRow) => row.id"
            :scroll-x="1490"
        />
        <div class="mt-4 flex justify-end">
            <NPagination
                v-model:page="page"
                v-model:page-size="size"
                :item-count="total"
                :page-sizes="[10, 20, 50]"
                show-size-picker
                @update:page="fetchLogs"
                @update:page-size="fetchLogs"
            />
        </div>
    </NCard>

    <NDrawer v-model:show="drawerShow" :width="720">
        <NDrawerContent title="操作日志详情" closable>
            <NDescriptions v-if="current" :column="isMobile ? 1 : 2" bordered size="small">
                <NDescriptionsItem label="操作人">{{ current.username }}</NDescriptionsItem>
                <NDescriptionsItem label="所属域">{{ current.domain }}</NDescriptionsItem>
                <NDescriptionsItem label="开始时间">{{ fmtTime(current.startTime) }}</NDescriptionsItem>
                <NDescriptionsItem label="耗时">{{ fmtDuration(current.duration) }}</NDescriptionsItem>
                <NDescriptionsItem label="模块">{{ current.moduleName || "-" }}</NDescriptionsItem>
                <NDescriptionsItem label="描述">{{ current.description || "-" }}</NDescriptionsItem>
                <NDescriptionsItem label="方法">
                    <NTag size="small" :type="methodTypeMap[current.method] ?? 'default'" :bordered="false">
                        {{ current.method }}
                    </NTag>
                </NDescriptionsItem>
                <NDescriptionsItem label="IP">{{ current.ip }}</NDescriptionsItem>
                <NDescriptionsItem label="URL" :span="2">
                    <span class="break-all">{{ current.url }}</span>
                </NDescriptionsItem>
                <NDescriptionsItem label="请求ID" :span="2">{{ current.requestId }}</NDescriptionsItem>
            </NDescriptions>
            <div v-if="current" class="mt-4 space-y-3">
                <div>
                    <div class="mb-1 text-[13px] font-medium text-[#1f2430]">请求参数（params）</div>
                    <pre class="max-h-[220px] overflow-auto rounded-md bg-[#f6f7f9] p-3 text-xs text-[#4a4f57]">{{ jsonText(current.params) }}</pre>
                </div>
                <div>
                    <div class="mb-1 text-[13px] font-medium text-[#1f2430]">请求体（body）</div>
                    <pre class="max-h-[220px] overflow-auto rounded-md bg-[#f6f7f9] p-3 text-xs text-[#4a4f57]">{{ jsonText(current.body) }}</pre>
                </div>
                <div>
                    <div class="mb-1 text-[13px] font-medium text-[#1f2430]">响应（response）</div>
                    <pre class="max-h-[220px] overflow-auto rounded-md bg-[#f6f7f9] p-3 text-xs text-[#4a4f57]">{{ jsonText(current.response) }}</pre>
                </div>
            </div>
        </NDrawerContent>
    </NDrawer>
</template>
