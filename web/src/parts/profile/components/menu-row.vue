<script setup lang="ts">
withDefaults(defineProps<{
    /** Vant 图标名；用 `#icon` 插槽放自定义图标时可不传 */
    icon?: string;
    title: string;
    /** 右侧说明文字 */
    hint?: string;
    tone?: "blue" | "violet" | "green" | "amber";
}>(), {
    icon: "",
    hint: "",
    tone: "blue",
});

defineEmits<{
    click: [];
}>();
</script>

<template>
    <button
        class="flex w-full cursor-pointer items-center gap-2.5 border-t border-[#EEF2F7] px-3.5 py-2.5 text-left transition-colors first:border-t-0 active:bg-[#F9FAFB] lg:gap-3 lg:px-4 lg:py-3.5 lg:hover:bg-[#F9FAFB]"
        type="button"
        @click="$emit('click')"
    >
        <span
            class="flex h-8 w-8 shrink-0 items-center justify-center rounded-xl lg:h-9 lg:w-9"
            :class="{
                'bg-[#F5F3FF] text-[#7C3AED]': tone === 'violet',
                'bg-[#ECFDF5] text-[#16A34A]': tone === 'green',
                'bg-[#FFF8EB] text-[#F59E0B]': tone === 'amber',
                'bg-[#EFF6FF] text-[#3B82F6]': tone === 'blue',
            }"
        >
            <slot name="icon">
                <van-icon v-if="icon" :name="icon" class="text-[17px] lg:text-[19px]" />
            </slot>
        </span>
        <span class="flex-1 text-[14px] text-[#111827]">{{ title }}</span>
        <span v-if="hint" class="shrink-0 text-[12px] text-[#98A2B3]">{{ hint }}</span>
        <van-icon name="arrow" class="shrink-0 text-[14px] text-[#C7CCD6] lg:text-[16px]" />
    </button>
</template>
