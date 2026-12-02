<script setup lang="ts">
import { NTag } from "naive-ui";

defineProps<{
    title: string;
    desc?: string;
    mock?: boolean;
}>();
</script>

<template>
    <div class="page-header mb-4 flex min-w-0 flex-col items-stretch gap-3">
        <div class="min-w-0">
            <div class="flex items-center gap-2">
                <h2 class="truncate text-lg font-semibold text-[#1f2430]">{{ title }}</h2>
                <NTag v-if="mock" size="small" type="warning" :bordered="false">MOCK 数据</NTag>
            </div>
            <p v-if="desc" class="mt-1 break-words text-[13px] leading-relaxed text-[#8a8f99]">{{ desc }}</p>
        </div>
        <div v-if="$slots.actions" class="page-header-actions flex min-w-0 flex-wrap items-center justify-start gap-2 sm:justify-end">
            <slot name="actions" />
        </div>
    </div>
</template>
