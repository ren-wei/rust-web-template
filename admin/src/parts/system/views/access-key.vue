<script setup lang="ts">
import {
    NButton,
    NCard,
    NDataTable,
    NInput,
    NModal,
    NForm,
    NFormItem,
    NSelect,
    NTag,
    NPagination,
    NAlert,
    type DataTableColumns,
} from "naive-ui";
import { computed, h, onMounted, reactive, ref } from "vue";
import { AccessKeyApi, DomainApi } from "api-doc";
import PageHeader from "@/parts/shared/components/page-header.vue";
import { fmtTime } from "@/parts/shared/utils/format";
import { statusLabel, statusType } from "@/parts/shared/utils/status";

type AccessKeyRow = AccessKeyApi.SysAccessKeyResponse;

interface KeyForm {
    domain: string;
    status: AccessKeyApi.Status;
    description?: string;
}

const loading = ref(false);
const rows = ref<AccessKeyRow[]>([]);
const total = ref(0);
const page = ref(1);
const size = ref(10);
const keywords = ref("");
const domainOptions = ref<{ label: string; value: string }[]>([]);

const showCreate = ref(false);
const saving = ref(false);
const form = reactive<KeyForm>({ domain: "built-in", status: AccessKeyApi.Status.Enabled });

const secretModal = ref(false);
const createdSecret = ref("");

const statusOptions = [
    { label: "启用", value: AccessKeyApi.Status.Enabled },
    { label: "停用", value: AccessKeyApi.Status.Disabled },
];

async function fetchDomains() {
    try {
        const res = await DomainApi.getPaginatedDomains({ current: 1, size: 100 });
        domainOptions.value = (res?.records ?? []).map((d) => ({
            label: `${d.name} (${d.code})`,
            value: d.code,
        }));
    } catch {
        domainOptions.value = [{ label: "built-in", value: "built-in" }];
    }
}

async function fetchKeys() {
    loading.value = true;
    try {
        const res = await AccessKeyApi.getPaginatedAccessKeys({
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

function openCreate() {
    Object.assign(form, { domain: "built-in", status: "enabled", description: "" });
    showCreate.value = true;
}

async function handleCreate() {
    if (!form.domain) return window.$message?.warning("请选择所属域");
    saving.value = true;
    try {
        const created = await AccessKeyApi.createAccessKey({
            domain: form.domain,
            status: form.status,
            description: form.description?.trim() || undefined,
        });
        showCreate.value = false;
        createdSecret.value = created?.access_key_secret ?? "";
        secretModal.value = true;
        await fetchKeys();
    } catch {
        // 拦截器已提示
    } finally {
        saving.value = false;
    }
}

function handleDelete(row: AccessKeyRow) {
    window.$dialog?.warning({
        title: "删除访问密钥",
        content: `确认删除密钥「${row.access_key_id}」？使用该密钥的自动化脚本将立即失效。`,
        positiveText: "删除",
        negativeText: "取消",
        onPositiveClick: async() => {
            try {
                await AccessKeyApi.deleteAccessKey(String(row.id));
                window.$message?.success("已删除");
                await fetchKeys();
            } catch {
                // 拦截器已提示
            }
        },
    });
}

async function copySecret() {
    try {
        await navigator.clipboard.writeText(createdSecret.value);
        window.$message?.success("已复制到剪贴板");
    } catch {
        window.$message?.error("复制失败，请手动复制");
    }
}

const columns = computed<DataTableColumns<AccessKeyRow>>(() => [
    { title: "KeyID", key: "access_key_id", width: 180 },
    { title: "所属域", key: "domain", width: 130 },
    { title: "描述", key: "description", ellipsis: { tooltip: true }, render: (row) => row.description ?? "-" },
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
    {
        title: "操作",
        key: "actions",
        width: 100,
        fixed: "right",
        render: (row) =>
            h(
                NButton,
                { size: "small", quaternary: true, type: "error", onClick: () => handleDelete(row) },
                { default: () => "删除" },
            ),
    },
]);

onMounted(() => {
    fetchKeys();
    fetchDomains();
});
</script>

<template>
    <NCard>
        <PageHeader title="访问密钥" desc="为自动化脚本/开放接口签发访问密钥。Secret 仅创建时展示一次，请及时保存。">
            <template #actions>
                <NInput
                    v-model:value="keywords"
                    placeholder="搜索 KeyID / 描述"
                    clearable
                    style="width: 220px"
                    @keyup.enter="fetchKeys"
                    @clear="fetchKeys"
                />
                <NButton @click="fetchKeys">查询</NButton>
                <NButton type="primary" @click="openCreate">创建密钥</NButton>
            </template>
        </PageHeader>

        <NDataTable
            :columns="columns"
            :data="rows"
            :loading="loading"
            :row-key="(row: AccessKeyRow) => row.id"
            :scroll-x="1000"
        />
        <div class="mt-4 flex justify-end">
            <NPagination
                v-model:page="page"
                v-model:page-size="size"
                :item-count="total"
                :page-sizes="[10, 20, 50]"
                show-size-picker
                @update:page="fetchKeys"
                @update:page-size="fetchKeys"
            />
        </div>
    </NCard>

    <NModal v-model:show="showCreate" preset="card" title="创建访问密钥" style="width: 560px">
        <NForm label-placement="left" label-width="86">
            <NFormItem label="所属域">
                <NSelect v-model:value="form.domain" :options="domainOptions" filterable />
            </NFormItem>
            <NFormItem label="状态">
                <NSelect v-model:value="form.status" :options="statusOptions" />
            </NFormItem>
            <NFormItem label="描述">
                <NInput v-model:value="form.description" type="textarea" :rows="3" placeholder="选填，标识用途" />
            </NFormItem>
        </NForm>
        <template #footer>
            <div class="flex justify-end gap-2">
                <NButton @click="showCreate = false">取消</NButton>
                <NButton type="primary" :loading="saving" @click="handleCreate">创建</NButton>
            </div>
        </template>
    </NModal>

    <NModal v-model:show="secretModal" preset="card" title="密钥已生成" style="width: 620px">
        <NAlert type="warning" class="mb-3">
            Secret 仅在创建时展示一次，关闭后无法再次查看，只能删除后重建。请立即复制并妥善保存。
        </NAlert>
        <div class="flex items-center gap-2">
            <NInput :value="createdSecret" readonly />
            <NButton type="primary" @click="copySecret">复制</NButton>
        </div>
        <template #footer>
            <div class="flex justify-end">
                <NButton type="primary" @click="secretModal = false">我已保存</NButton>
            </div>
        </template>
    </NModal>
</template>
