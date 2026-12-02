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
    NSpace,
    NTag,
    NPagination,
    type DataTableColumns,
} from "naive-ui";
import { computed, h, onMounted, reactive, ref } from "vue";
import { RoleApi, UserApi } from "api-doc";
import PageHeader from "@/parts/shared/components/page-header.vue";
import { fmtTime } from "@/parts/shared/utils/format";
import { statusLabel, statusType } from "@/parts/shared/utils/status";

type UserRow = UserApi.SysUserResponse;

interface UserForm {
    id?: string;
    domain: string;
    username: string;
    password: string;
    nickName: string;
    email?: string;
    phoneNumber?: string;
    status: UserApi.Status;
    roleIds: number[];
}

const loading = ref(false);
const rows = ref<UserRow[]>([]);
const total = ref(0);
const page = ref(1);
const size = ref(10);
const keywords = ref("");
const showModal = ref(false);
const editingId = ref<string | null>(null);
const saving = ref(false);
const roleOptions = ref<{ label: string; value: number }[]>([]);

// 系统已收敛为单域，账号一律归属内置域且不允许切换
const domainOptions = [{ label: "内置域 (built-in)", value: "built-in" }];

const emptyForm = (): UserForm => ({
    domain: "built-in",
    username: "",
    password: "",
    nickName: "",
    status: UserApi.Status.Enabled,
    roleIds: [],
});

const form = reactive<UserForm>(emptyForm());

const statusOptions = [
    { label: "启用", value: UserApi.Status.Enabled },
    { label: "停用", value: UserApi.Status.Disabled },
    { label: "禁用", value: UserApi.Status.Banned },
];

async function fetchRoles() {
    try {
        const res = await RoleApi.getPaginatedRoles({ current: 1, size: 100 });
        roleOptions.value = (res?.records ?? []).map((role) => ({
            label: `${role.name} (${role.code})`,
            value: role.id,
        }));
    } catch {
        // 拦截器已提示
    }
}

async function fetchUsers() {
    loading.value = true;
    try {
        const res = await UserApi.getPaginatedUsers({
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
    editingId.value = null;
    Object.assign(form, emptyForm());
    showModal.value = true;
}

function openEdit(row: UserRow) {
    editingId.value = row.id;
    Object.assign(form, {
        domain: "built-in",
        username: row.username,
        password: "",
        nickName: row.nickName,
        email: row.email || undefined,
        phoneNumber: row.phoneNumber || undefined,
        status: row.status,
        roleIds: (row.roles ?? []).map((role) => role.id),
    });
    showModal.value = true;
}

function validate(): string | null {
    if (!form.username.trim()) return "请输入用户名";
    if (!form.nickName.trim()) return "请输入昵称";
    if (form.password.length < 6) return editingId.value ? "更新账号需重新设置密码（至少 6 位）" : "初始密码至少 6 位";
    return null;
}

async function handleSave() {
    const error = validate();
    if (error) {
        window.$message?.warning(error);
        return;
    }
    saving.value = true;
    try {
        const base = {
            domain: form.domain,
            username: form.username.trim(),
            password: form.password,
            nickName: form.nickName.trim(),
            email: form.email?.trim() || undefined,
            phoneNumber: form.phoneNumber?.trim() || undefined,
            status: form.status,
            roleIds: form.roleIds,
        };
        if (editingId.value) {
            await UserApi.updateUser({ id: editingId.value, ...base });
            window.$message?.success("账号已更新");
        } else {
            await UserApi.createUser(base);
            window.$message?.success("账号已创建");
        }
        showModal.value = false;
        await fetchUsers();
    } catch {
        // 拦截器已提示
    } finally {
        saving.value = false;
    }
}

function handleDelete(row: UserRow) {
    if (row.builtIn) {
        window.$message?.warning("预置账号不允许删除");
        return;
    }
    window.$dialog?.warning({
        title: "删除账号",
        content: `确认删除系统账号「${row.username}」吗？删除后该账号将无法登录。`,
        positiveText: "删除",
        negativeText: "取消",
        onPositiveClick: async() => {
            try {
                await UserApi.deleteUser(row.id);
                window.$message?.success("已删除");
                await fetchUsers();
            } catch {
                // 拦截器已提示
            }
        },
    });
}

function renderActions(row: UserRow) {
    const actions = [
        h(
            NButton,
            { size: "small", quaternary: true, type: "primary", onClick: () => openEdit(row) },
            { default: () => "编辑" },
        ),
    ];
    if (!row.builtIn) {
        actions.push(
            h(
                NButton,
                {
                    size: "small",
                    quaternary: true,
                    type: "error",
                    onClick: () => handleDelete(row),
                },
                { default: () => "删除" },
            ),
        );
    }
    return h(NSpace, null, { default: () => actions });
}

const columns = computed<DataTableColumns<UserRow>>(() => [
    { title: "用户名", key: "username", width: 120, fixed: "left" },
    { title: "昵称", key: "nick_name", width: 110 },
    {
        title: "所属域",
        key: "domain",
        width: 110,
        render: (row) =>
            h(
                NTag,
                { size: "small", bordered: false },
                { default: () => row.domain },
            ),
    },
    {
        title: "角色",
        key: "roles",
        width: 180,
        render: (row) => {
            const roles = row.roles ?? [];
            if (roles.length === 0) return "-";
            return h(
                NSpace,
                { size: 4 },
                {
                    default: () =>
                        roles.map((role) =>
                            h(
                                NTag,
                                { size: "small", type: "info", bordered: false },
                                { default: () => role.name },
                            ),
                        ),
                },
            );
        },
    },
    {
        title: "邮箱",
        key: "email",
        width: 170,
        ellipsis: { tooltip: true },
        render: (row) => String(row.email ?? "-"),
    },
    {
        title: "手机号",
        key: "phone_number",
        width: 120,
        render: (row) => String(row.phoneNumber ?? "-"),
    },
    {
        title: "状态",
        key: "status",
        width: 80,
        render: (row) =>
            h(
                NTag,
                { size: "small", type: statusType(row.status), bordered: false },
                { default: () => statusLabel(row.status) },
            ),
    },
    { title: "创建时间", key: "createdAt", width: 160, render: (row) => fmtTime(row.createdAt) },
    {
        title: "操作",
        key: "actions",
        width: 130,
        fixed: "right",
        render: (row) => renderActions(row),
    },
]);

onMounted(() => {
    fetchUsers();
    fetchRoles();
});
</script>

<template>
    <NCard>
        <PageHeader
            title="系统账号"
            desc="维护可登录后台的系统账号及其角色、状态；域已收敛为单域。"
        >
            <template #actions>
                <NInput
                    v-model:value="keywords"
                    placeholder="搜索用户名"
                    clearable
                    style="width: 220px"
                    @keyup.enter="fetchUsers"
                    @clear="fetchUsers"
                />
                <NButton @click="fetchUsers">查询</NButton>
                <NButton type="primary" @click="openCreate">创建账号</NButton>
            </template>
        </PageHeader>

        <NDataTable
            :columns="columns"
            :data="rows"
            :loading="loading"
            :row-key="(row: UserRow) => row.id"
            :scroll-x="1180"
        />
        <div class="mt-4 flex justify-end">
            <NPagination
                v-model:page="page"
                v-model:page-size="size"
                :item-count="total"
                :page-sizes="[10, 20, 50]"
                show-size-picker
                @update:page="fetchUsers"
                @update:page-size="fetchUsers"
            />
        </div>
    </NCard>

    <NModal
        v-model:show="showModal"
        preset="card"
        :title="editingId ? '编辑账号' : '创建账号'"
        style="width: 560px"
    >
        <NForm label-placement="left" label-width="86">
            <NFormItem label="所属域">
                <NSelect v-model:value="form.domain" :options="domainOptions" disabled />
            </NFormItem>
            <NFormItem label="用户名">
                <NInput v-model:value="form.username" placeholder="登录用户名" :disabled="!!editingId" />
            </NFormItem>
            <NFormItem :label="editingId ? '重置密码' : '初始密码'">
                <NInput
                    v-model:value="form.password"
                    type="password"
                    show-password-on="click"
                    placeholder="至少 6 位（更新账号需重新设置）"
                />
            </NFormItem>
            <NFormItem label="昵称">
                <NInput v-model:value="form.nickName" placeholder="显示昵称" />
            </NFormItem>
            <NFormItem label="角色">
                <NSelect
                    v-model:value="form.roleIds"
                    :options="roleOptions"
                    multiple
                    placeholder="可多选，保存后需重新登录才生效"
                />
            </NFormItem>
            <NFormItem label="邮箱">
                <NInput v-model:value="form.email" placeholder="选填" />
            </NFormItem>
            <NFormItem label="手机号">
                <NInput v-model:value="form.phoneNumber" placeholder="选填" />
            </NFormItem>
            <NFormItem label="状态">
                <NSelect v-model:value="form.status" :options="statusOptions" />
            </NFormItem>
        </NForm>
        <template #footer>
            <div class="flex justify-end gap-2">
                <NButton @click="showModal = false">取消</NButton>
                <NButton type="primary" :loading="saving" @click="handleSave">保存</NButton>
            </div>
        </template>
    </NModal>
</template>
