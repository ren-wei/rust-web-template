<script setup lang="ts">
import {
    NCard,
    NDataTable,
    NInput,
    NButton,
    NTag,
    NPagination,
    NAlert,
    type DataTableColumns,
} from "naive-ui";
import { computed, h, onMounted, ref } from "vue";
import { OrganizationApi } from "api-doc";
import PageHeader from "@/parts/shared/components/page-header.vue";
import { fmtTime } from "@/parts/shared/utils/format";
import { statusLabel, statusType } from "@/parts/shared/utils/status";

type OrgRow = OrganizationApi.SysOrganizationModel;

const loading = ref(false);
const rows = ref<OrgRow[]>([]);
const total = ref(0);
const page = ref(1);
const size = ref(10);
const keywords = ref("");

async function fetchOrganizations() {
    loading.value = true;
    try {
        const res = await OrganizationApi.getPaginatedOrganizations({
            current: page.value,
            size: size.value,
            keywords: keywords.value || undefined,
        });
        rows.value = res.records;
        total.value = res.total;
    } catch {
        // 拦截器已提示
    } finally {
        loading.value = false;
    }
}

const columns = computed<DataTableColumns<OrgRow>>(() => [
    { title: "组织名称", key: "name", width: 180 },
    { title: "组织编码", key: "code", width: 150 },
    {
        title: "上级组织",
        key: "pid",
        width: 140,
        render: (row) =>
            rows.value.find((r) => r.id === row.pid)?.name ?? (row.pid === "0" ? "—" : row.pid),
    },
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
    { title: "创建人", key: "created_by", width: 110 },
]);

onMounted(fetchOrganizations);
</script>

<template>
    <NCard>
        <PageHeader title="组织管理" desc="查看后台组织及其成员归属关系；组织维护能力待后端提供。">
            <template #actions>
                <NInput
                    v-model:value="keywords"
                    placeholder="搜索名称 / 编码"
                    clearable
                    style="width: 220px"
                    @keyup.enter="fetchOrganizations"
                    @clear="fetchOrganizations"
                />
                <NButton @click="fetchOrganizations">查询</NButton>
            </template>
        </PageHeader>

        <NAlert type="warning" class="mb-3" :show-icon="true">
            新增下级、编辑、删除等组织维护能力依赖后端业务 API（[规划]），暂以列表只读呈现。
        </NAlert>

        <NDataTable
            :columns="columns"
            :data="rows"
            :loading="loading"
            :row-key="(row: OrgRow) => row.id"
            :scroll-x="1000"
        />
        <div class="mt-4 flex justify-end">
            <NPagination
                v-model:page="page"
                v-model:page-size="size"
                :item-count="total"
                :page-sizes="[10, 20, 50]"
                show-size-picker
                @update:page="fetchOrganizations"
                @update:page-size="fetchOrganizations"
            />
        </div>
    </NCard>
</template>
