<script setup lang="ts">
import {
    NButton,
    NCard,
    NDataTable,
    NInput,
    NTag,
    NPagination,
    type DataTableColumns,
} from "naive-ui";
import { computed, h, onMounted, ref } from "vue";
import { DomainApi } from "api-doc";
import PageHeader from "@/parts/shared/components/page-header.vue";
import { fmtTime } from "@/parts/shared/utils/format";
import { statusLabel, statusType } from "@/parts/shared/utils/status";

type DomainRow = DomainApi.SysDomainResponse;

const loading = ref(false);
const rows = ref<DomainRow[]>([]);
const total = ref(0);
const page = ref(1);
const size = ref(10);
const keywords = ref("");

async function fetchDomains() {
    loading.value = true;
    try {
        const res = await DomainApi.getPaginatedDomains({
            current: page.value,
            size: size.value,
            keywords: keywords.value || undefined,
        });
        rows.value = res?.records ?? [];
        total.value = res?.total ?? 0;
    } catch {
        // 拦截器已提示
    } finally {
        loading.value = false;
    }
}

const columns = computed<DataTableColumns<DomainRow>>(() => [
    { title: "域编码", key: "code", width: 140 },
    { title: "域名称", key: "name", width: 160 },
    { title: "备注", key: "description", ellipsis: { tooltip: true }, render: (row) => row.description ?? "-" },
    {
        title: "状态",
        key: "status",
        width: 90,
        render: (row) =>
            h(
                NTag,
                { size: "small", type: statusType(row.status), bordered: false },
                { default: () => statusLabel(row.status) },
            ),
    },
    { title: "创建时间", key: "created_at", width: 160, render: (row) => fmtTime(row.created_at) },
    {
        title: "创建人",
        key: "created_by_name",
        width: 110,
        render: (row) => row.created_by_name ?? row.created_by ?? "-",
    },
]);

onMounted(fetchDomains);
</script>

<template>
    <NCard>
        <PageHeader title="域管理" desc="系统已收敛为单域，域为只读数据，账号统一归属内置域。">
            <template #actions>
                <NInput
                    v-model:value="keywords"
                    placeholder="搜索名称"
                    clearable
                    style="width: 220px"
                    @keyup.enter="fetchDomains"
                    @clear="fetchDomains"
                />
                <NButton @click="fetchDomains">查询</NButton>
            </template>
        </PageHeader>

        <NDataTable
            :columns="columns"
            :data="rows"
            :loading="loading"
            :row-key="(row: DomainRow) => row.id"
            :scroll-x="800"
        />
        <div class="mt-4 flex justify-end">
            <NPagination
                v-model:page="page"
                v-model:page-size="size"
                :item-count="total"
                :page-sizes="[10, 20, 50]"
                show-size-picker
                @update:page="fetchDomains"
                @update:page-size="fetchDomains"
            />
        </div>
    </NCard>
</template>
