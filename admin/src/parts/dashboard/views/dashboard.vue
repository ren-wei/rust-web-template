<script setup lang="ts">
import {
    NAlert,
    NButton,
    NButtonGroup,
    NCard,
    NDescriptions,
    NDescriptionsItem,
    NSpin,
    NTag,
} from "naive-ui";
import { computed, onMounted, ref } from "vue";
import { DashboardApi, ScheduledTaskApi } from "api-doc";
import { RefreshOutline } from "@vicons/ionicons5";
import EChart from "@/parts/shared/components/echarts.vue";
import PageHeader from "@/parts/shared/components/page-header.vue";
import { fmtDuration, fmtTime, fmtNumber } from "@/parts/shared/utils/format";

const selectedDays = ref(14);
const stats = ref<DashboardApi.DashboardStatsResponse | null>(null);
const realtime = ref<DashboardApi.DashboardRealtimeResponse | null>(null);
const loading = ref(false);
const errorMessage = ref("");
const rangeOptions = [
    { label: "7 天", value: 7 },
    { label: "14 天", value: 14 },
    { label: "30 天", value: 30 },
];

/**
 * KPI 卡片清单
 *
 * 模板只给「注册用户 / 登录 / 定时任务」这三类通用事实的计数，
 * 新业务模块要加自己的指标时，在后端 `dashboard_service` 的响应里补字段，再在这里加卡片。
 */
const kpiSections = computed(() => {
    const kpis = stats.value?.kpis;
    if (!kpis) return [];
    return [
        {
            title: "当前与今日",
            desc: "当前数据与今日新增",
            cards: [
                { label: "注册用户", value: fmtNumber(kpis.current.userCount), trend: `今日 +${fmtNumber(kpis.current.userCreatedToday)} · 本月 +${fmtNumber(kpis.cumulative.userCreatedThisMonth)}` },
                { label: "今日登录", value: fmtNumber(kpis.current.loginsToday), trend: `累计登录 ${fmtNumber(kpis.cumulative.totalLogins)} 次` },
                { label: "今日任务失败", value: fmtNumber(kpis.current.taskFailuresToday), trend: "定时任务执行记录" },
                { label: "后台账号", value: fmtNumber(kpis.cumulative.adminUserCount), trend: "系统管理里的运营账号" },
            ],
        },
        {
            title: "累计与本月",
            desc: "历史累计与本月新增",
            cards: [
                { label: "累计注册用户", value: fmtNumber(kpis.cumulative.userCount), trend: `本月新增 ${fmtNumber(kpis.cumulative.userCreatedThisMonth)}` },
                { label: "累计登录次数", value: fmtNumber(kpis.cumulative.totalLogins), trend: `今日 ${fmtNumber(kpis.current.loginsToday)} 次` },
            ],
        },
    ];
});

const days = computed(() => stats.value?.trend.map((item) => item.date.slice(5)) ?? []);

const userOption = computed(() => ({
    tooltip: { trigger: "axis" },
    grid: { left: 8, right: 8, top: 32, bottom: 0, containLabel: true },
    xAxis: {
        type: "category",
        data: days.value,
        axisTick: { show: false },
        axisLabel: { fontSize: 10, color: "#b3b9c4" },
    },
    yAxis: { type: "value", minInterval: 1, axisLabel: { fontSize: 10, color: "#b3b9c4" }, splitLine: { lineStyle: { type: "dashed" } } },
    series: [
        {
            name: "累计用户数",
            type: "line",
            smooth: true,
            data: stats.value?.trend.map((item) => item.userCount) ?? [],
            itemStyle: { color: "#5b7fff" },
        },
    ],
}));

const activityOption = computed(() => ({
    tooltip: { trigger: "axis" },
    legend: { data: ["新增注册", "登录次数"], top: 0, itemWidth: 10, itemHeight: 10, textStyle: { fontSize: 12 } },
    grid: { left: 8, right: 8, top: 32, bottom: 0, containLabel: true },
    xAxis: {
        type: "category",
        data: days.value,
        axisTick: { show: false },
        axisLabel: { fontSize: 10, color: "#b3b9c4" },
    },
    yAxis: { type: "value", minInterval: 1, axisLabel: { fontSize: 10, color: "#b3b9c4" }, splitLine: { lineStyle: { type: "dashed" } } },
    series: [
        {
            name: "新增注册",
            type: "bar",
            data: stats.value?.trend.map((item) => item.usersCreated) ?? [],
            barMaxWidth: 12,
            itemStyle: { color: "#14b8a6", borderRadius: [2, 2, 0, 0] },
        },
        {
            name: "登录次数",
            type: "line",
            smooth: true,
            data: stats.value?.trend.map((item) => item.logins) ?? [],
            itemStyle: { color: "#f97316" },
        },
    ],
}));

const recentTasks = ref<ScheduledTaskApi.AdminScheduledTaskRecordResponse[]>([]);
const recentTasksLoading = ref(false);

const healthItems = computed(() => realtime.value?.services ?? []);

const lastUpdatedLabel = computed(() => {
    if (!stats.value) return "";
    return `更新于 ${fmtTime(stats.value.generatedAt)}`;
});

function healthLabel(type: DashboardApi.DashboardHealthServiceType) {
    const labels: Record<DashboardApi.DashboardHealthServiceType, string> = {
        [DashboardApi.DashboardHealthServiceType.Database]: "数据库",
        [DashboardApi.DashboardHealthServiceType.Redis]: "缓存服务",
        [DashboardApi.DashboardHealthServiceType.ObjectStorage]: "对象存储",
        [DashboardApi.DashboardHealthServiceType.Scheduler]: "定时任务",
    };
    return labels[type];
}

function healthTagType(status: DashboardApi.DashboardHealthStatus) {
    return status === DashboardApi.DashboardHealthStatus.Healthy
        ? "success"
        : status === DashboardApi.DashboardHealthStatus.Unknown
          ? "warning"
          : "error";
}

function healthStatusLabel(status: DashboardApi.DashboardHealthStatus) {
    const labels: Record<DashboardApi.DashboardHealthStatus, string> = {
        [DashboardApi.DashboardHealthStatus.Healthy]: "正常",
        [DashboardApi.DashboardHealthStatus.Unhealthy]: "异常",
        [DashboardApi.DashboardHealthStatus.Unknown]: "未知",
    };
    return labels[status];
}

async function fetchRecentTasks() {
    recentTasksLoading.value = true;
    try {
        const page = await ScheduledTaskApi.listScheduledTaskRecords({ current: 1, size: 4 });
        recentTasks.value = page?.records ?? [];
    } catch {
        // 拦截器已提示
    } finally {
        recentTasksLoading.value = false;
    }
}

async function refreshDashboard(force = false) {
    loading.value = true;
    errorMessage.value = "";
    try {
        const [dashboardStats, dashboardRealtime] = await Promise.all([
            DashboardApi.getDashboardStats({
                days: selectedDays.value,
                refresh: force ? true : undefined,
            }),
            DashboardApi.getDashboardRealtime(),
        ]);
        stats.value = dashboardStats;
        realtime.value = dashboardRealtime;
        await fetchRecentTasks();
    } catch (error) {
        errorMessage.value = error instanceof Error ? error.message : "看板数据加载失败";
    } finally {
        loading.value = false;
    }
}

function selectDays(days: number) {
    if (selectedDays.value === days) return;
    selectedDays.value = days;
    refreshDashboard(false);
}

onMounted(() => refreshDashboard(false));
</script>

<template>
    <div class="space-y-4">
        <NCard :bordered="false" class="!bg-white">
            <PageHeader
                title="概览看板"
                desc="账号与系统运行状况一屏查看，可手动刷新。"
            >
                <template #actions>
                    <div class="flex items-center gap-3">
                        <span v-if="lastUpdatedLabel" class="text-xs text-[#8a8f99]">
                            {{ lastUpdatedLabel }}
                        </span>
                        <NButton
                            size="small"
                            quaternary
                            title="刷新数据"
                            aria-label="刷新数据"
                            :loading="loading"
                            @click="refreshDashboard(true)"
                        >
                            <template #icon>
                                <RefreshOutline />
                            </template>
                        </NButton>
                    </div>
                </template>
            </PageHeader>

            <NAlert v-if="errorMessage" type="error" class="mb-4">{{ errorMessage }}</NAlert>
            <NSpin :show="loading">
                <div v-for="section in kpiSections" :key="section.title" class="mb-5 last:mb-0">
                    <div class="mb-2 flex flex-wrap items-baseline gap-x-3 gap-y-1">
                        <span class="text-sm font-medium text-[#1f2430]">{{ section.title }}</span>
                        <span class="text-xs text-[#8a8f99]">{{ section.desc }}</span>
                    </div>
                    <div class="grid grid-cols-1 gap-3 sm:grid-cols-2 xl:grid-cols-4">
                        <div v-for="card in section.cards" :key="card.label">
                            <div class="rounded-xl border border-[#eef0f3] bg-white p-4">
                                <div class="text-[13px] text-[#8a8f99]">{{ card.label }}</div>
                                <div class="mt-1 text-[26px] font-semibold text-[#1f2430]">{{ card.value }}</div>
                                <div class="mt-1 text-xs text-[#5b7fff]">{{ card.trend }}</div>
                            </div>
                        </div>
                    </div>
                </div>
            </NSpin>
        </NCard>

        <NCard :bordered="false">
            <div class="mb-3 flex items-center justify-between gap-3">
                <div class="text-sm font-medium text-[#1f2430]">趋势</div>
                <NButtonGroup size="small" class="shrink-0">
                    <NButton
                        v-for="option in rangeOptions"
                        :key="option.value"
                        :type="selectedDays === option.value ? 'primary' : 'default'"
                        @click="selectDays(option.value)"
                    >
                        {{ option.label }}
                    </NButton>
                </NButtonGroup>
            </div>
            <div class="grid grid-cols-1 gap-6 xl:grid-cols-2">
                <div class="min-w-0">
                    <div class="mb-2 text-xs text-[#8a8f99]">累计用户趋势</div>
                    <EChart :option="userOption" height="220px" />
                </div>
                <div class="min-w-0">
                    <div class="mb-2 text-xs text-[#8a8f99]">注册与登录趋势</div>
                    <EChart :option="activityOption" height="220px" />
                </div>
            </div>
        </NCard>

        <div class="grid grid-cols-1 gap-4 xl:grid-cols-2">
            <NCard title="服务状态" :bordered="false">
                <NDescriptions :column="1" label-placement="left" size="small" bordered>
                    <NDescriptionsItem
                        v-for="item in healthItems"
                        :key="item.type"
                        :label="healthLabel(item.type)"
                    >
                        <NTag
                            size="small"
                            :type="healthTagType(item.status)"
                            :bordered="false"
                        >
                            {{ healthStatusLabel(item.status) }}
                        </NTag>
                        <span v-if="item.latencyMs !== null" class="ml-2 text-xs text-[#8a8f99]">
                            {{ item.latencyMs }} ms
                        </span>
                        <div v-if="item.error" class="mt-1 break-words text-xs text-[#ff6b6b]">
                            {{ item.error }}
                        </div>
                    </NDescriptionsItem>
                </NDescriptions>
            </NCard>

            <NCard title="最近定时任务" :bordered="false">
                <div v-if="recentTasksLoading" class="py-4 text-center text-xs text-[#8a8f99]">加载中...</div>
                <div v-else-if="recentTasks.length === 0" class="py-4 text-center text-xs text-[#8a8f99]">暂无执行记录</div>
                <div v-else class="space-y-3">
                    <div v-for="task in recentTasks" :key="task.id">
                        <div class="flex items-center justify-between text-[13px]">
                            <span class="truncate text-[#333a45]">{{ task.taskName }}</span>
                            <NTag
                                size="small"
                                :type="task.status === 'success' ? 'success' : 'error'"
                                :bordered="false"
                            >
                                {{ task.status === "success" ? "成功" : "失败" }}
                            </NTag>
                        </div>
                        <div class="mt-1 text-xs text-[#b3b9c4]">
                            执行于 {{ fmtTime(task.completedAt) }} · 耗时 {{ fmtDuration(task.durationMs) }}
                        </div>
                        <div v-if="task.errorMessage" class="mt-1 break-words text-xs text-[#ff6b6b]">
                            {{ task.errorMessage }}
                        </div>
                    </div>
                </div>
            </NCard>
        </div>
    </div>
</template>
