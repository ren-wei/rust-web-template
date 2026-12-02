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
    NTag,
    type DataTableColumns,
} from "naive-ui";
import { computed, h, onMounted, ref } from "vue";
import { LoginLogApi } from "api-doc";
import PageHeader from "@/parts/shared/components/page-header.vue";
import { fmtTime } from "@/parts/shared/utils/format";
import { downloadBlob, fmtFilterTime } from "@/parts/shared/utils/download";

type LogRow = LoginLogApi.SysLoginLogModel;

const loading = ref(false);
const exporting = ref(false);
const rows = ref<LogRow[]>([]);
const total = ref(0);
const page = ref(1);
const size = ref(10);
const keywords = ref("");
const result = ref<string | null>(null);
const range = ref<[number, number] | null>(null);

const resultOptions = [
    { label: "成功", value: "success" },
    { label: "失败", value: "failed" },
];

function buildFilter(): LoginLogApi.LoginLogFilter {
    return {
        keywords: keywords.value || undefined,
        result: result.value ?? undefined,
        startTime: fmtFilterTime(range.value?.[0]),
        endTime: fmtFilterTime(range.value?.[1]),
    };
}

async function fetchLogs() {
    loading.value = true;
    try {
        const res = await LoginLogApi.getPaginatedLoginLogs({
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
    result.value = null;
    range.value = null;
    handleSearch();
}

async function handleExport() {
    exporting.value = true;
    try {
        const blob = await LoginLogApi.exportLoginLogs({ ...buildFilter() });
        downloadBlob(blob, `login-logs-${Date.now()}.csv`);
        window.$message?.success("导出已开始下载");
    } catch {
        window.$message?.error("导出失败");
    } finally {
        exporting.value = false;
    }
}

const columns = computed<DataTableColumns<LogRow>>(() => [
    { title: "登录时间", key: "loginTime", width: 170, render: (row) => fmtTime(row.loginTime) },
    { title: "账号", key: "username", width: 120 },
    { title: "域", key: "domain", width: 100 },
    {
        title: "类型",
        key: "type",
        width: 90,
        render: (row) =>
            h(NTag, { size: "small", bordered: false, type: "info" }, { default: () => row.type || "PC" }),
    },
    {
        title: "结果",
        key: "result",
        width: 90,
        render: (row) =>
            h(
                NTag,
                {
                    size: "small",
                    bordered: false,
                    type: row.result === "failed" ? "error" : "success",
                },
                { default: () => (row.result === "failed" ? "失败" : "成功") },
            ),
    },
    { title: "失败原因", key: "failReason", width: 160, ellipsis: { tooltip: true }, render: (row) => row.failReason ?? "-" },
    { title: "IP", key: "ip", width: 130 },
    { title: "地址", key: "address", width: 180, ellipsis: { tooltip: true }},
    { title: "User-Agent", key: "userAgent", ellipsis: { tooltip: true }, render: (row) => row.userAgent ?? "-" },
    { title: "请求ID", key: "requestId", width: 140, ellipsis: { tooltip: true }},
]);

onMounted(fetchLogs);
</script>

<template>
    <NCard>
        <PageHeader title="登录日志" desc="后台登录行为审计，只读；支持按时间范围与登录结果筛选并导出 CSV。">
            <template #actions>
                <NSpace align="center">
                    <NDatePicker
                        v-model:value="range"
                        type="datetimerange"
                        clearable
                        style="width: 360px"
                        @update:value="handleSearch"
                    />
                    <NSelect
                        v-model:value="result"
                        :options="resultOptions"
                        placeholder="结果"
                        clearable
                        style="width: 110px"
                        @update:value="handleSearch"
                    />
                    <NInput
                        v-model:value="keywords"
                        placeholder="搜索账号 / IP / 域"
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
            :scroll-x="1350"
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
</template>
