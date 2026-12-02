<script setup lang="ts">
withDefaults(defineProps<{
    title: string;
    eyebrow?: string;
    description?: string;
}>(), {
    eyebrow: "",
    description: "",
});
</script>

<template>
    <div class="mb-[18px] hidden items-end justify-between gap-6 lg:flex">
        <div class="min-w-0">
            <div v-if="eyebrow" class="text-[10px] font-bold uppercase tracking-[0.12em] text-[#8E98A8]">
                {{ eyebrow }}
            </div>
            <h1 class="mt-1 text-[25px] font-bold leading-[1.2] tracking-[-0.035em] text-[#111827]">
                {{ title }}
            </h1>
            <p v-if="description" class="mt-1.5 text-[12px] text-[#667085]">{{ description }}</p>
        </div>
        <div class="flex shrink-0 items-center gap-2">
            <slot />
        </div>
    </div>
</template>
