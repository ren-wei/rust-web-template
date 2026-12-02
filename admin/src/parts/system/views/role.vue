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
    NDrawer,
    NDrawerContent,
    NTabs,
    NTabPane,
    NTree,
    NEmpty,
    NSpin,
    NAlert,
    type DataTableColumns,
    type TreeOption,
} from "naive-ui";
import { computed, h, onMounted, reactive, ref } from "vue";
import { RoleApi, MenuApi, EndpointApi, AuthenticationApi } from "api-doc";
import PageHeader from "@/parts/shared/components/page-header.vue";
import { fmtTime } from "@/parts/shared/utils/format";
import { statusLabel, statusType } from "@/parts/shared/utils/status";

type RoleRow = RoleApi.RoleResponse;

interface RoleForm {
    id?: string;
    code: string;
    name: string;
    pid: string;
    description?: string;
    status: RoleApi.Status;
}

const loading = ref(false);
const rows = ref<RoleRow[]>([]);
const total = ref(0);
const page = ref(1);
const size = ref(10);
const keywords = ref("");
const parentOptions = ref<{ label: string; value: string }[]>([]);

const showModal = ref(false);
const editingId = ref<number | null>(null);
const saving = ref(false);

const emptyForm = (): RoleForm => ({ code: "", name: "", pid: "0", status: RoleApi.Status.Enabled });
const form = reactive<RoleForm>(emptyForm());

// 授权抽屉状态
const authDrawerShow = ref(false);
const authTarget = ref<RoleRow | null>(null);
const activeTab = ref("menu");
const loadingMenuTree = ref(false);
const loadingEndpointTree = ref(false);
const menuTreeData = ref<TreeOption[]>([]);
const endpointTreeData = ref<TreeOption[]>([]);
const checkedRouteKeys = ref<Array<string | number>>([]);
const checkedEndpointKeys = ref<Array<string | number>>([]);
const savingAuth = ref(false);

const statusOptions = [
    { label: "启用", value: RoleApi.Status.Enabled },
    { label: "停用", value: RoleApi.Status.Disabled },
    { label: "禁用", value: RoleApi.Status.Banned },
];

async function fetchRoles() {
    loading.value = true;
    try {
        const res = await RoleApi.getPaginatedRoles({
            current: page.value,
            size: size.value,
            keywords: keywords.value || undefined,
        });
        rows.value = res?.records ?? [];
        total.value = res?.total ?? 0;
        parentOptions.value = (res?.records ?? [])
            .filter((r) => r.id !== editingId.value)
            .map((r) => ({ label: `${r.name} (${r.code})`, value: String(r.id) }));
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

function openEdit(row: RoleRow) {
    editingId.value = row.id;
    Object.assign(form, {
        code: row.code,
        name: row.name,
        pid: row.pid || "0",
        description: row.description || "",
        status: row.status,
    });
    showModal.value = true;
}

async function handleSave() {
    if (!form.code.trim()) return window.$message?.warning("请输入角色编码");
    if (!form.name.trim()) return window.$message?.warning("请输入角色名称");
    saving.value = true;
    try {
        const payload = {
            pid: form.pid,
            code: form.code.trim(),
            name: form.name.trim(),
            status: form.status,
            description: form.description?.trim() || undefined,
        };
        if (editingId.value) {
            await RoleApi.updateRole({ id: String(editingId.value), ...payload });
            window.$message?.success("角色已更新");
        } else {
            await RoleApi.createRole(payload);
            window.$message?.success("角色已创建");
        }
        showModal.value = false;
        await fetchRoles();
    } catch {
        // 拦截器已提示
    } finally {
        saving.value = false;
    }
}

function handleDelete(row: RoleRow) {
    window.$dialog?.warning({
        title: "删除角色",
        content: `确认删除角色「${row.name}」？删除前请确认没有账号在使用该角色。`,
        positiveText: "删除",
        negativeText: "取消",
        onPositiveClick: async() => {
            try {
                await RoleApi.deleteRole(String(row.id));
                window.$message?.success("已删除");
                await fetchRoles();
            } catch {
                // 拦截器已提示
            }
        },
    });
}

/** 菜单树 -> NTree 数据 */
function toMenuTreeOptions(nodes: MenuApi.MenuTree[]): TreeOption[] {
    return nodes.map((node) => {
        const route = node.routePath || node.routeName || "—";

        return {
            key: node.id,
            label: `${node.menuName}  (${route})`,
            children: node.children?.length ? toMenuTreeOptions(node.children) : undefined,
        };
    });
}

/** 端点树 -> NTree 数据 */
function toEndpointTreeOptions(nodes: EndpointApi.EndpointTree[]): TreeOption[] {
    return nodes.map((node) => {
        const isLeaf = !node.children || node.children.length === 0;
        return {
            key: node.id,
            label: isLeaf ? `${node.method ?? ""} ${node.path}` : (node.controller || node.resource || node.path),
            children: isLeaf ? undefined : toEndpointTreeOptions(node.children!),
        };
    });
}

async function openAuthDrawer(row: RoleRow) {
    authTarget.value = row;
    authDrawerShow.value = true;
    activeTab.value = "menu";
    checkedRouteKeys.value = [];
    checkedEndpointKeys.value = [];
    await Promise.all([loadMenuAuth(), loadEndpointAuth()]);
}

async function loadMenuAuth() {
    if (!authTarget.value) return;
    loadingMenuTree.value = true;
    try {
        const [tree, checked] = await Promise.all([
            MenuApi.treeMenu(),
            MenuApi.getAuthRoutes(String(authTarget.value.id)),
        ]);
        menuTreeData.value = toMenuTreeOptions(tree);
        checkedRouteKeys.value = checked;
    } catch {
        // 拦截器已提示
    } finally {
        loadingMenuTree.value = false;
    }
}

async function loadEndpointAuth() {
    if (!authTarget.value) return;
    loadingEndpointTree.value = true;
    try {
        const [tree, policies] = await Promise.all([
            EndpointApi.treeEndpoint(),
            EndpointApi.getAuthEndpoints(authTarget.value.code),
        ]);
        endpointTreeData.value = toEndpointTreeOptions(tree);

        // 后端按角色返回的是 casbin 策略（v2=path, v3=method），归一化路径后与端点清单匹配
        const flatten: EndpointApi.EndpointTree[] = [];
        const visit = (nodes: EndpointApi.EndpointTree[]) => {
            nodes.forEach((n) => {
                if (!n.children?.length && n.path) flatten.push(n);
                if (n.children?.length) visit(n.children);
            });
        };
        visit(tree);
        const policySet = new Set(
            (policies as Array<Record<string, string>>)
                .filter((p) => p.v2 && p.v3)
                .map((p) => `${p.v3.toUpperCase()} ${normalizePath(p.v2)}`),
        );
        checkedEndpointKeys.value = flatten
            .filter((ep) => policySet.has(`${(ep.method ?? "").toUpperCase()} ${normalizePath(ep.path)}`))
            .map((ep) => ep.id);
    } catch {
        // 拦截器已提示
    } finally {
        loadingEndpointTree.value = false;
    }
}

/** 去掉 /admin 前缀与路径参数占位符，便于与 casbin 策略路径匹配 */
function normalizePath(path: string): string {
    return path.replace(/^\/admin/, "").replace(/\/:[^/]+/g, "");
}

async function saveMenuAuth() {
    if (!authTarget.value) return;
    savingAuth.value = true;
    try {
        await AuthenticationApi.assignRoutes({
            domain: "built-in",
            roleId: String(authTarget.value.id),
            routeIds: checkedRouteKeys.value.map((key) => Number(key)).filter((n) => Number.isFinite(n)),
        });
        window.$message?.success("菜单权限已保存");
    } catch {
        // 拦截器已提示
    } finally {
        savingAuth.value = false;
    }
}

async function saveEndpointAuth() {
    if (!authTarget.value) return;
    savingAuth.value = true;
    try {
        await AuthenticationApi.assignPermission({
            domain: "built-in",
            roleId: String(authTarget.value.id),
            permissions: checkedEndpointKeys.value.map(String),
        });
        window.$message?.success("接口权限已保存");
    } catch {
        // 拦截器已提示
    } finally {
        savingAuth.value = false;
    }
}

const columns = computed<DataTableColumns<RoleRow>>(() => [
    { title: "角色编码", key: "code", width: 150 },
    { title: "角色名称", key: "name", width: 150 },
    {
        title: "父角色",
        key: "pid",
        width: 100,
        render: (row) =>
            rows.value.find((r) => String(r.id) === row.pid)?.name ?? (row.pid === "0" ? "—" : row.pid),
    },
    { title: "备注", key: "description", ellipsis: { tooltip: true }, render: (row) => row.description ?? "-" },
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
    { title: "创建时间", key: "created_at", width: 160, render: (row) => fmtTime(row.created_at) },
    {
        title: "操作",
        key: "actions",
        width: 220,
        fixed: "right",
        render: (row) =>
            h(NSpace, null, {
                default: () => [
                    h(NButton, { size: "small", quaternary: true, type: "primary", onClick: () => openEdit(row) }, { default: () => "编辑" }),
                    h(NButton, { size: "small", quaternary: true, type: "info", onClick: () => openAuthDrawer(row) }, { default: () => "授权" }),
                    h(NButton, { size: "small", quaternary: true, type: "error", onClick: () => handleDelete(row) }, { default: () => "删除" }),
                ],
            }),
    },
]);

onMounted(fetchRoles);
</script>

<template>
    <NCard>
        <PageHeader title="角色管理" desc="维护角色及其菜单/接口授权范围，控制后台可见与可操作能力。">
            <template #actions>
                <NInput
                    v-model:value="keywords"
                    placeholder="搜索角色名称"
                    clearable
                    style="width: 220px"
                    @keyup.enter="fetchRoles"
                    @clear="fetchRoles"
                />
                <NButton @click="fetchRoles">查询</NButton>
                <NButton type="primary" @click="openCreate">创建角色</NButton>
            </template>
        </PageHeader>

        <NDataTable
            :columns="columns"
            :data="rows"
            :loading="loading"
            :row-key="(row: RoleRow) => row.id"
            :scroll-x="1000"
        />
        <div class="mt-4 flex justify-end">
            <NPagination
                v-model:page="page"
                v-model:page-size="size"
                :item-count="total"
                :page-sizes="[10, 20, 50]"
                show-size-picker
                @update:page="fetchRoles"
                @update:page-size="fetchRoles"
            />
        </div>
    </NCard>

    <NModal
        v-model:show="showModal"
        preset="card"
        :title="editingId ? '编辑角色' : '创建角色'"
        style="width: 560px"
    >
        <NForm label-placement="left" label-width="86">
            <NFormItem label="角色编码">
                <NInput v-model:value="form.code" placeholder="如 OPERATOR，唯一且不可修改" :disabled="!!editingId" />
            </NFormItem>
            <NFormItem label="角色名称">
                <NInput v-model:value="form.name" placeholder="如 运营管理员" />
            </NFormItem>
            <NFormItem label="父角色">
                <NSelect
                    v-model:value="form.pid"
                    :options="[{ label: '无（顶层角色）', value: '0' }, ...parentOptions]"
                    filterable
                />
            </NFormItem>
            <NFormItem label="备注">
                <NInput v-model:value="form.description" type="textarea" :rows="3" placeholder="选填" />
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

    <NDrawer v-model:show="authDrawerShow" :width="760">
        <NDrawerContent :title="`角色授权：${authTarget?.name ?? ''}`" closable>
            <NAlert type="info" class="mb-3" :show-icon="true">
                勾选菜单/接口后保存，将覆盖该角色在 built-in 域下的原有授权。
            </NAlert>
            <NTabs v-model:value="activeTab" type="line">
                <NTabPane name="menu" tab="菜单/路由">
                    <div class="min-h-[360px]">
                        <NSpin :show="loadingMenuTree">
                            <NTree
                                v-if="menuTreeData.length"
                                v-model:checked-keys="checkedRouteKeys"
                                :data="menuTreeData"
                                checkable
                                selectable
                                cascade
                                default-expand-all
                                block-line
                            />
                            <NEmpty v-else-if="!loadingMenuTree" description="暂无菜单数据" class="py-16" />
                        </NSpin>
                    </div>
                </NTabPane>
                <NTabPane name="endpoint" tab="接口权限">
                    <div class="min-h-[360px]">
                        <NSpin :show="loadingEndpointTree">
                            <NTree
                                v-if="endpointTreeData.length"
                                v-model:checked-keys="checkedEndpointKeys"
                                :data="endpointTreeData"
                                checkable
                                selectable
                                cascade
                                block-line
                            />
                            <NEmpty v-else-if="!loadingEndpointTree" description="暂无接口数据" class="py-16" />
                        </NSpin>
                    </div>
                </NTabPane>
            </NTabs>
            <template #footer>
                <div class="flex justify-end gap-2">
                    <NButton @click="authDrawerShow = false">关闭</NButton>
                    <NButton
                        type="primary"
                        :loading="savingAuth"
                        :disabled="!authTarget"
                        @click="activeTab === 'menu' ? saveMenuAuth() : saveEndpointAuth()"
                    >
                        保存当前 Tab 授权
                    </NButton>
                </div>
            </template>
        </NDrawerContent>
    </NDrawer>
</template>
