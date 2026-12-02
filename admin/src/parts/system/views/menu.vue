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
    NInputNumber,
    NCheckbox,
    NTag,
    NAlert,
    NEmpty,
    NSpin,
    type DataTableColumns,
} from "naive-ui";
import { computed, h, onMounted, reactive, ref } from "vue";
import { MenuApi } from "api-doc";
import PageHeader from "@/parts/shared/components/page-header.vue";
import { statusLabel, statusType } from "@/parts/shared/utils/status";

interface MenuForm {
    menu_type: MenuApi.MenuType;
    menu_name: string;
    // 下面这几个页面没有输入项：编辑时从详情原样带回来（后端 update 是整行覆盖，
    // 落下的字段会被写成 NULL）
    icon_type?: number;
    path_param?: string;
    active_menu?: string;
    i18n_key?: string;
    multi_tab?: boolean;
    icon?: string;
    route_name: string;
    route_path: string;
    component: string;
    pid: string;
    sequence: number;
    status: MenuApi.Status;
    hide_in_menu: boolean;
    constant: boolean;
    keep_alive: boolean;
    href?: string;
}

const loading = ref(false);
const tree = ref<MenuApi.MenuTree[]>([]);
const constantRoutes = ref<MenuApi.MenuRoute[]>([]);
const showModal = ref(false);
const editingId = ref<number | null>(null);
const saving = ref(false);

const emptyForm = (): MenuForm => ({
    menu_type: MenuApi.MenuType.Menu,
    menu_name: "",
    icon_type: undefined,
    path_param: undefined,
    active_menu: undefined,
    i18n_key: undefined,
    multi_tab: undefined,
    icon: "",
    route_name: "",
    route_path: "",
    component: "",
    pid: "0",
    sequence: 0,
    status: MenuApi.Status.Enabled,
    hide_in_menu: false,
    constant: false,
    keep_alive: false,
    href: "",
});
const form = reactive<MenuForm>(emptyForm());

const typeOptions = [
    { label: "目录", value: MenuApi.MenuType.Directory },
    { label: "菜单", value: MenuApi.MenuType.Menu },
];
const statusOptions = [
    { label: "启用", value: MenuApi.Status.Enabled },
    { label: "停用", value: MenuApi.Status.Disabled },
];

async function fetchTree() {
    loading.value = true;
    try {
        const [treeRes, constantRes] = await Promise.all([
            MenuApi.treeMenu(),
            MenuApi.getConstantRoutes(),
        ]);
        tree.value = treeRes;
        constantRoutes.value = constantRes;
    } catch {
        // 拦截器已提示
    } finally {
        loading.value = false;
    }
}

interface ParentOption {
    label: string;
    value: string;
    depth: number;
}

const parentOptions = computed<ParentOption[]>(() => {
    const result: ParentOption[] = [{ label: "根节点（顶级）", value: "0", depth: 0 }];
    const walk = (nodes: MenuApi.MenuTree[], depth: number) => {
        nodes.forEach((node) => {
            result.push({ label: node.menuName, value: String(node.id), depth });
            if (node.children?.length) walk(node.children, depth + 1);
        });
    };
    walk(tree.value, 1);
    return result;
});

async function openEdit(row: MenuApi.MenuTree) {
    editingId.value = row.id;
    Object.assign(form, emptyForm());
    try {
        const detail = await MenuApi.getMenu(row.id);
        Object.assign(form, {
            menu_type: detail.menu_type,
            menu_name: detail.menu_name,
            icon_type: detail.icon_type,
            path_param: detail.path_param,
            active_menu: detail.active_menu,
            i18n_key: detail.i18n_key,
            multi_tab: detail.multi_tab,
            icon: detail.icon || "",
            route_name: detail.route_name,
            route_path: detail.route_path,
            component: detail.component,
            pid: detail.pid,
            sequence: detail.sequence,
            status: detail.status,
            hide_in_menu: detail.hide_in_menu ?? false,
            constant: detail.constant,
            keep_alive: detail.keep_alive ?? false,
            href: detail.href || "",
        });
        showModal.value = true;
    } catch {
        // 拦截器已提示
    }
}

async function handleSave() {
    const id = editingId.value;
    if (id === null) return;
    if (!form.menu_name.trim()) return window.$message?.warning("请输入菜单名称");
    if (!form.route_name.trim()) return window.$message?.warning("请输入路由名称");
    if (!form.route_path.trim()) return window.$message?.warning("请输入路由路径");
    saving.value = true;
    try {
        const payload = {
            menu_type: form.menu_type,
            menu_name: form.menu_name.trim(),
            icon_type: form.icon_type,
            path_param: form.path_param,
            active_menu: form.active_menu,
            i18n_key: form.i18n_key,
            multi_tab: form.multi_tab,
            icon: form.icon?.trim() || undefined,
            route_name: form.route_name.trim(),
            route_path: form.route_path.trim(),
            component: form.component?.trim() || "",
            pid: form.pid,
            sequence: form.sequence,
            status: form.status,
            hide_in_menu: form.hide_in_menu,
            constant: form.constant,
            keep_alive: form.keep_alive,
            href: form.href?.trim() || undefined,
        };
        await MenuApi.updateMenu({ id, ...payload });
        window.$message?.success("菜单已更新");
        showModal.value = false;
        await fetchTree();
    } catch {
        // 拦截器已提示
    } finally {
        saving.value = false;
    }
}

const columns = computed<DataTableColumns<MenuApi.MenuTree>>(() => [
    { title: "菜单名称", key: "menuName", width: 170 },
    { title: "路由路径", key: "routePath", width: 190 },
    { title: "组件", key: "component", width: 180, ellipsis: { tooltip: true }},
    { title: "图标", key: "icon", width: 120, ellipsis: { tooltip: true }, render: (row) => row.icon || "-" },
    {
        title: "类型",
        key: "menuType",
        width: 90,
        render: (row) =>
            h(
                NTag,
                {
                    size: "small",
                    type: row.menuType === MenuApi.MenuType.Directory ? "info" : "default",
                    bordered: false,
                },
                { default: () => (row.menuType === MenuApi.MenuType.Directory ? "目录" : "菜单") },
            ),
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
    { title: "排序", key: "sequence", width: 70 },
    {
        title: "操作",
        key: "actions",
        width: 90,
        fixed: "right",
        render: (row) =>
            h(NButton, { size: "small", quaternary: true, type: "primary", onClick: () => openEdit(row) }, { default: () => "编辑" }),
    },
]);

onMounted(fetchTree);
</script>

<template>
    <NCard>
        <PageHeader title="菜单/路由管理" desc="维护后台菜单树与路由元数据，决定侧边栏与页面可达性。" />

        <NAlert type="info" class="mb-3" :show-icon="true">
            常量路由 {{ constantRoutes.length }} 条（登录/403/404 等框架固定页由前端内置）。目录用于分组不出现在叶子导航；按钮级权限可通过 hide_in_menu 隐藏。
        </NAlert>

        <NSpin :show="loading">
            <NDataTable
                v-if="tree.length"
                :columns="columns"
                :data="tree"
                :row-key="(row: MenuApi.MenuTree) => row.id"
                default-expand-all
                :scroll-x="1200"
                :max-height="640"
            />
            <NEmpty v-else-if="!loading" description="暂无菜单数据" class="py-16" />
        </NSpin>
    </NCard>

    <NModal
        v-model:show="showModal"
        preset="card"
        title="编辑菜单"
        style="width: 620px"
    >
        <NForm label-placement="left" label-width="100">
            <div class="grid grid-cols-1 gap-x-4 sm:grid-cols-2">
                <NFormItem label="菜单类型">
                    <NSelect v-model:value="form.menu_type" :options="typeOptions" />
                </NFormItem>
                <NFormItem label="菜单名称">
                    <NInput v-model:value="form.menu_name" placeholder="如 角色管理" />
                </NFormItem>
                <NFormItem label="路由名称">
                    <NInput v-model:value="form.route_name" placeholder="如 manage_role" />
                </NFormItem>
                <NFormItem label="路由路径">
                    <NInput v-model:value="form.route_path" placeholder="如 /role" />
                </NFormItem>
                <NFormItem label="组件">
                    <NInput v-model:value="form.component" placeholder="前端组件路径，可留空" />
                </NFormItem>
                <NFormItem label="图标">
                    <NInput v-model:value="form.icon" placeholder="选填，如 carbon:user-role" />
                </NFormItem>
                <NFormItem label="父级">
                    <NSelect
                        v-model:value="form.pid"
                        filterable
                        :options="parentOptions.map((p) => ({ label: `${'  '.repeat(p.depth)}${p.label}`, value: p.value }))"
                    />
                </NFormItem>
                <NFormItem label="排序">
                    <NInputNumber v-model:value="form.sequence" :min="0" style="width: 100%" />
                </NFormItem>
            </div>
            <NFormItem label="状态">
                <NSelect v-model:value="form.status" :options="statusOptions" />
            </NFormItem>
            <div class="mb-2 flex flex-wrap gap-6 pl-[100px]">
                <NCheckbox v-model:checked="form.hide_in_menu">在菜单中隐藏</NCheckbox>
                <NCheckbox v-model:checked="form.constant">常量路由</NCheckbox>
                <NCheckbox v-model:checked="form.keep_alive">缓存页面</NCheckbox>
            </div>
            <NFormItem label="外链地址">
                <NInput v-model:value="form.href" placeholder="选填，外链菜单地址" />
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
