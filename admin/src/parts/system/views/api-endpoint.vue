<script setup lang="ts">
import {
    NCard,
    NDataTable,
    NInput,
    NButton,
    NSelect,
    NTag,
    NPagination,
    NEmpty,
    type DataTableColumns,
} from "naive-ui";
import { computed, h, onMounted, ref } from "vue";
import { EndpointApi, RoleApi } from "api-doc";
import PageHeader from "@/parts/shared/components/page-header.vue";

type EndpointRow = EndpointApi.SysEndpointModel;

const loading = ref(false);
const rows = ref<EndpointRow[]>([]);
const total = ref(0);
const page = ref(1);
const size = ref(20);
const keywords = ref("");

const roleOptions = ref<{ label: string; value: string }[]>([]);
const selectedRole = ref<string | null>(null);
const policies = ref<Array<Record<string, string>>>([]);
const loadingPolicies = ref(false);

const methodTypeMap: Record<string, "info" | "success" | "warning" | "error" | "default"> = {
    GET: "info",
    POST: "success",
    PUT: "warning",
    DELETE: "error",
    PATCH: "warning",
};

async function fetchEndpoints() {
    loading.value = true;
    try {
        const res = await EndpointApi.getPaginatedEndpoints({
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

async function loadRoles() {
    try {
        const res = await RoleApi.getPaginatedRoles({ current: 1, size: 200 });
        roleOptions.value = (res?.records ?? []).map((r) => ({
            label: `${r.name} (${r.code})`,
            value: r.code,
        }));
    } catch {
        // 拦截器已提示
    }
}

async function loadRolePolicies(code: string) {
    loadingPolicies.value = true;
    try {
        policies.value = (await EndpointApi.getAuthEndpoints(code)) as Array<Record<string, string>>;
    } catch {
        policies.value = [];
    } finally {
        loadingPolicies.value = false;
    }
}

function handleRoleChange(code: string | null) {
    selectedRole.value = code;
    policies.value = [];
    if (code) loadRolePolicies(code);
}

const columns = computed<DataTableColumns<EndpointRow>>(() => [
    {
        title: "方法",
        key: "method",
        width: 90,
        render: (row) =>
            h(
                NTag,
                { size: "small", type: methodTypeMap[row.method] ?? "default", bordered: false },
                { default: () => row.method },
            ),
    },
    { title: "路径", key: "path", width: 320, ellipsis: { tooltip: true }},
    { title: "资源", key: "resource", width: 130 },
    { title: "动作", key: "action", width: 130 },
    { title: "控制器", key: "controller", width: 160 },
    { title: "描述", key: "summary", ellipsis: { tooltip: true }, render: (row) => row.summary ?? "-" },
]);

const policyColumns: DataTableColumns<Record<string, string>> = [
    { title: "角色", key: "v0", width: 120, render: (row) => row.v0 },
    { title: "域", key: "v1", width: 120, render: (row) => row.v1 },
    {
        title: "路径",
        key: "v2",
        render: (row) => row.v2,
    },
    {
        title: "方法",
        key: "v3",
        width: 100,
        render: (row) =>
            h(
                NTag,
                { size: "small", type: methodTypeMap[row.v3] ?? "default", bordered: false },
                { default: () => row.v3 || "-" },
            ),
    },
];

onMounted(() => {
    fetchEndpoints();
    loadRoles();
});
</script>

<template>
    <div class="space-y-4">
        <NCard>
            <PageHeader title="接口权限" desc="全量接口由后端启动时注册（RouteInfo），前端只读展示。按角色授权在「角色管理 → 授权 → 接口权限」完成。">
                <template #actions>
                    <NInput
                        v-model:value="keywords"
                        placeholder="搜索方法 / 路径 / 资源"
                        clearable
                        style="width: 240px"
                        @keyup.enter="fetchEndpoints"
                        @clear="fetchEndpoints"
                    />
                    <NButton @click="fetchEndpoints">查询</NButton>
                </template>
            </PageHeader>

            <NDataTable
                :columns="columns"
                :data="rows"
                :loading="loading"
                :row-key="(row: EndpointRow) => row.id"
                :scroll-x="1000"
                :max-height="480"
            />
            <div class="mt-4 flex justify-end">
                <NPagination
                    v-model:page="page"
                    v-model:page-size="size"
                    :item-count="total"
                    :page-sizes="[10, 20, 50, 100]"
                    show-size-picker
                    @update:page="fetchEndpoints"
                    @update:page-size="fetchEndpoints"
                />
            </div>
        </NCard>

        <NCard>
            <div class="mb-3 flex items-center gap-3">
                <span class="text-sm font-medium text-[#1f2430]">按角色查看已授权接口</span>
                <NSelect
                    v-model:value="selectedRole"
                    :options="roleOptions"
                    placeholder="选择角色"
                    clearable
                    filterable
                    style="width: 260px"
                    @update:value="handleRoleChange"
                />
            </div>
            <NDataTable
                v-if="policies.length"
                :columns="policyColumns"
                :data="policies"
                :loading="loadingPolicies"
                :scroll-x="900"
                :max-height="360"
            />
            <NEmpty v-else description="选择角色后展示其 casbin 接口授权策略" class="py-10" />
        </NCard>
    </div>
</template>
