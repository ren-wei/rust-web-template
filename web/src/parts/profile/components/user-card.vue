<script setup lang="ts">
defineProps<{
    /** 用户名显示名，为空时展示兜底文案 */
    name?: string;
    /** 头像地址，为空时用首字兜底 */
    avatar?: string;
    /** 首字兜底内容 */
    avatarText?: string;
    /** 邮箱或手机号 */
    contact?: string;
    /** 账号被禁用时展示标识 */
    banned?: boolean;
}>();

defineEmits<{
    open: [];
}>();
</script>

<template>
    <button
        class="flex w-full items-center gap-2.5 rounded-[20px] bg-white p-3 text-left shadow-[0_8px_30px_rgba(15,23,42,0.04)] transition-transform active:scale-[0.99] lg:gap-3 lg:p-4"
        type="button"
        @click="$emit('open')"
    >
        <span v-if="avatar" class="h-11 w-11 shrink-0 overflow-hidden rounded-full lg:h-14 lg:w-14">
            <img :src="avatar" :alt="name || '头像'" class="h-full w-full object-cover" />
        </span>
        <span
            v-else
            class="flex h-11 w-11 shrink-0 items-center justify-center rounded-full bg-gradient-to-br from-[#60A5FA] to-[#3B82F6] text-[18px] font-semibold text-white lg:h-14 lg:w-14 lg:text-[20px]"
        >
            {{ avatarText || "?" }}
        </span>

        <span class="min-w-0 flex-1">
            <span class="flex items-center gap-1.5">
                <span class="truncate text-[16px] font-semibold text-[#111827]">{{ name || "未设置用户名" }}</span>
                <span
                    v-if="banned"
                    class="shrink-0 rounded-full bg-[#FFF8EB] px-2 py-0.5 text-[11px] font-semibold text-[#B45309]"
                >
                    已禁用
                </span>
            </span>
            <span class="mt-0.5 block truncate text-[12px] text-[#98A2B3] lg:mt-1">{{ contact }}</span>
        </span>

        <van-icon name="arrow" class="shrink-0 text-[14px] text-[#C7CCD6] lg:text-[16px]" />
    </button>
</template>
