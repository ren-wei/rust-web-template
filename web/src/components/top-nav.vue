<script setup lang="ts">
import { useTopNavStore } from "@/stores/top-nav";

const store = useTopNavStore();
</script>

<template>
    <!-- 高度与全站移动标题栏基准一致（--van-nav-bar-height: 52px），不随左右图标内容伸缩 -->
    <div class="relative z-50 flex h-[52px] items-center justify-between px-4">
        <!-- 左侧按钮 -->
        <div class="flex h-[22px] w-10 items-center">
            <template v-if="store.leftIcon">
                <van-icon
                    :name="store.leftIcon"
                    class="tap cursor-pointer text-[22px] text-[#111827]"
                    @click="store.onLeftClick?.()"
                />
            </template>
            <template v-else-if="store.showBack">
                <van-icon
                    name="arrow-left"
                    class="tap cursor-pointer text-[20px] text-[#111827]"
                    @click="store.onBackClick?.()"
                />
            </template>
        </div>

        <!-- 标题 -->
        <div class="text-[16px] font-semibold text-[#111827]">{{ store.title }}</div>

        <!-- 右侧按钮 -->
        <div class="flex w-10 items-center justify-end">
            <template v-if="store.rightIcon">
                <van-icon
                    :name="store.rightIcon"
                    class="tap cursor-pointer text-[22px] text-[#111827]"
                    @click="store.onRightClick?.()"
                />
            </template>
            <template v-else-if="store.showAvatar">
                <div
                    class="tap flex h-8 w-8 cursor-pointer items-center justify-center rounded-full bg-[#EFF6FF] text-xl text-[#3B82F6]"
                    @click="store.onAvatarClick?.()"
                >
                    <van-icon name="user-circle-o" />
                </div>
            </template>
        </div>
    </div>
</template>
