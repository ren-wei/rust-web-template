<script setup lang="ts">
import { onBeforeUnmount, ref, watch } from "vue";
import { useIsDesktop } from "@/utils/desktop";

interface MenuAction {
    key: string;
    name: string;
    color?: string;
    disabled?: boolean;
}

type PopoverPlacement = "top" | "top-start" | "top-end" | "bottom" | "bottom-start" | "bottom-end" | "left" | "left-start" | "left-end" | "right" | "right-start" | "right-end";

withDefaults(defineProps<{
    actions: MenuAction[];
    cancelText?: string;
    placement?: PopoverPlacement;
}>(), {
    cancelText: "取消",
    placement: "bottom-end",
});

const emit = defineEmits<{
    select: [key: string];
}>();

const isDesktop = useIsDesktop();
const show = ref(false);

/** 同一时刻只允许一个菜单打开：模块级单例，后打开的会关掉先打开的 */
type MenuCloser = (() => void) & { menuId: symbol };
let activeCloser: MenuCloser | null = null;
const menuId = Symbol("action-menu");
const closer = Object.assign(
    () => {
        show.value = false;
    },
    { menuId },
);

/** 触发按钮会阻止冒泡，桌面端由这里显式切换 Popover，移动端直接打开底部面板 */
const open = () => {
    show.value = isDesktop.value ? !show.value : true;
};

const select = (key: string) => {
    show.value = false;
    emit("select", key);
};

const onSheetSelect = (action: MenuAction) => {
    select(action.key);
};

/** Vant Popover 的点击外部关闭只监听 touchstart，桌面端需要自己收起菜单，避免残留菜单误触发行的展开/选中 */
const onPointerDownAway = (event: PointerEvent) => {
    const target = event.target as Element | null;
    if (target?.closest(".van-popover, .van-popover__wrapper")) {
        return;
    }
    show.value = false;
};

const toggleAwayListener = (listening: boolean) => {
    if (listening) {
        document.addEventListener("pointerdown", onPointerDownAway, true);
    } else {
        document.removeEventListener("pointerdown", onPointerDownAway, true);
    }
};

watch(show, (visible) => {
    if (visible) {
        const prev = activeCloser;
        activeCloser = closer;
        if (prev && prev !== closer) {
            prev();
        }
    } else if (activeCloser === closer) {
        activeCloser = null;
    }
});

watch(
    () => [show.value, isDesktop.value] as const,
    ([visible, desktop]) => toggleAwayListener(visible && desktop),
    { immediate: true },
);

onBeforeUnmount(() => {
    toggleAwayListener(false);
    if (activeCloser === closer) {
        activeCloser = null;
    }
});
</script>

<template>
    <van-popover
        v-if="isDesktop"
        v-model:show="show"
        :placement="placement"
        theme="light"
        :show-arrow="false"
        :offset="[0, 6]"
        teleport="body"
    >
        <div class="min-w-[150px] p-1">
            <button
                v-for="action in actions"
                :key="action.key"
                type="button"
                class="flex h-9 w-full cursor-pointer items-center rounded-lg px-3 text-left text-[12px] font-medium text-[#111827] transition-colors hover:bg-[#F5F7FA] disabled:cursor-not-allowed disabled:text-[#C0C6D0]"
                :style="action.color ? { color: action.color } : undefined"
                :disabled="action.disabled"
                @click="select(action.key)"
            >
                {{ action.name }}
            </button>
        </div>

        <template #reference>
            <slot name="trigger" :open="open" />
        </template>
    </van-popover>

    <template v-else>
        <slot name="trigger" :open="open" />
        <van-action-sheet
            v-model:show="show"
            :actions="actions"
            :cancel-text="cancelText"
            close-on-click-action
            teleport="body"
            @select="onSheetSelect"
        />
    </template>
</template>
