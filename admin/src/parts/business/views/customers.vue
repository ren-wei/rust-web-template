<script setup lang="ts">
import {
    NAlert,
    NButton,
    NCard,
    NDataTable,
    NDescriptions,
    NDescriptionsItem,
    NDrawer,
    NDrawerContent,
    NInput,
    NPagination,
    NPopconfirm,
    NSelect,
    NSpace,
    NTag,
    type DataTableColumns,
} from "naive-ui";
import { computed, h, onMounted, ref } from "vue";
import { CustomerApi } from "api-doc";
import PageHeader from "@/parts/shared/components/page-header.vue";
import { fmtTime } from "@/parts/shared/utils/format";
import { statusLabel, statusType } from "@/parts/shared/utils/status";
import { useIsMobile } from "@/composables/use-mobile";

type CustomerRow = CustomerApi.CustomerUserResponse;

const statusOptions = [
    { label: "全部状态", value: "" },
    { label: "启用", value: CustomerApi.Status.Enabled },
    { label: "禁用", value: CustomerApi.Status.Banned },
];

const loading = ref(false);
const rows = ref<CustomerRow[]>([]);
const total = ref(0);
const page = ref(1);
const size = ref(10);
const keywords = ref("");
const status = ref("");

const detailVisible = ref(false);
const detail = ref<CustomerRow | null>(null);
const detailLoading = ref(false);
const submitting = ref(false);
const error = ref("");
const isMobile = useIsMobile();

async function fetchCustomers() {
    loading.value = true;
    error.value = "";
    try {
        const res = await CustomerApi.listCustomers({
            current: page.value,
            size: size.value,
            keywords: keywords.value || undefined,
            status: (status.value || undefined) as CustomerApi.Status | undefined,
        });
        rows.value = res.records;
        total.value = res.total;
    } catch {
        // 拦截器已提示
    } finally {
        loading.value = false;
    }
}

function search() {
    page.value = 1;
    fetchCustomers();
}

async function openDetail(row: CustomerRow) {
    detailVisible.value = true;
    detailLoading.value = true;
    try {
        detail.value = await CustomerApi.getCustomer(row.id);
    } catch {
        detail.value = row;
    } finally {
        detailLoading.value = false;
    }
}

async function updateStatus(row: CustomerRow, next: CustomerApi.Status) {
    submitting.value = true;
    error.value = "";
    try {
        const res = await CustomerApi.updateCustomerStatus(row.id, { status: next });
        rows.value = rows.value.map((item) => (item.id === row.id ? { ...item, status: res.status } : item));
    } catch {
        // 拦截器已提示
    } finally {
        submitting.value = false;
    }
}

const columns = computed<DataTableColumns<CustomerRow>>(() => [
    { title: "用户名", key: "username", width: 160, ellipsis: { tooltip: true } },
    { title: "邮箱", key: "email", width: 200, render: (row) => row.email ?? "-" },
    { title: "手机号", key: "phone_number", width: 140, render: (row) => row.phoneNumber ?? "-" },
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
    {
        title: "在线",
        key: "isOnline",
        width: 80,
        render: (row) =>
            row.isOnline ? h(NTag, { size: "small", type: "success", bordered: false }, { default: () => "在线" }) : "-",
    },
    { title: "最近登录", key: "lastLoginAt", width: 170, render: (row) => fmtTime(row.lastLoginAt) },
    { title: "注册时间", key: "createdAt", width: 170, render: (row) => fmtTime(row.createdAt) },
    {
        title: "操作",
        key: "actions",
        width: 180,
        fixed: isMobile.value ? undefined : "right",
        render: (row) =>
            h(NSpace, { size: 8 }, {
                default: () => [
                    h(NButton, { size: "small", onClick: () => openDetail(row) }, { default: () => "详情" }),
                    row.status === CustomerApi.Status.Enabled
                        ? h(
                            NPopconfirm,
                            { onPositiveClick: () => updateStatus(row, CustomerApi.Status.Banned) },
                            {
                                trigger: () =>
                                    h(
                                        NButton,
                                        { size: "small", type: "error", tertiary: true, loading: submitting.value },
                                        { default: () => "禁用" },
                                    ),
                                default: () => `确认禁用「${row.username}」？禁用后该账号无法登录。`,
                            },
                        )
                        : h(
                            NButton,
                            {
                                size: "small",
                                type: "primary",
                                tertiary: true,
                                loading: submitting.value,
                                onClick: () => updateStatus(row, CustomerApi.Status.Enabled),
                            },
                            { default: () => "启用" },
                        ),
                ],
            }),
    },
]);

onMounted(fetchCustomers);
</script>

<template>
    <NCard>
        <PageHeader title="用户管理" desc="平台注册账号的后台运营视角：检索、查看详情、启用与禁用。">
            <template #actions>
                <NInput
                    v-model:value="keywords"
                    placeholder="搜索用户名 / 邮箱 / 手机号"
                    clearable
                    style="width: 220px"
                    @keyup.enter="search"
                    @clear="search"
                />
                <NSelect
                    v-model:value="status"
                    :options="statusOptions"
                    style="width: 140px"
                    @update:value="search"
                />
                <NButton @click="search">查询</NButton>
            </template>
        </PageHeader>

        <NAlert v-if="error" type="error" class="mb-3" :show-icon="true">{{ error }}</NAlert>

        <NDataTable
            :columns="columns"
            :data="rows"
            :loading="loading"
            :row-key="(row: CustomerRow) => row.id"
            :scroll-x="1100"
            size="small"
            :pagination="false"
        />

        <div class="mt-4 flex justify-end">
            <NPagination
                v-model:page="page"
                :page-count="Math.max(1, Math.ceil(total / size))"
                :item-count="total"
                show-size-picker
                :page-sizes="[10, 20, 50]"
                v-model:page-size="size"
                @update:page="fetchCustomers"
                @update:page-size="search"
            />
        </div>

        <NDrawer v-model:show="detailVisible" :width="420">
            <NDrawerContent title="用户详情" closable>
                <div v-if="detailLoading" class="text-[13px] text-[#8a8f99]">加载中…</div>
                <NDescriptions
                    v-else-if="detail"
                    label-placement="left"
                    :column="1"
                    bordered
                    size="small"
                >
                    <NDescriptionsItem label="ID">{{ detail.id }}</NDescriptionsItem>
                    <NDescriptionsItem label="用户名">{{ detail.username }}</NDescriptionsItem>
                    <NDescriptionsItem label="邮箱">{{ detail.email ?? "-" }}</NDescriptionsItem>
                    <NDescriptionsItem label="手机号">{{ detail.phoneNumber ?? "-" }}</NDescriptionsItem>
                    <NDescriptionsItem label="状态">
                        <NTag size="small" :type="statusType(detail.status)" :bordered="false">
                            {{ statusLabel(detail.status) }}
                        </NTag>
                    </NDescriptionsItem>
                    <NDescriptionsItem label="最近在线">{{ detail.isOnline ? "5 分钟内有过请求" : "—" }}</NDescriptionsItem>
                    <NDescriptionsItem label="最近登录">{{ fmtTime(detail.lastLoginAt) }}</NDescriptionsItem>
                    <NDescriptionsItem label="注册时间">{{ fmtTime(detail.createdAt) }}</NDescriptionsItem>
                </NDescriptions>
            </NDrawerContent>
        </NDrawer>
    </NCard>
</template>
