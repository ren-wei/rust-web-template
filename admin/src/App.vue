<script setup lang="ts">
import { NConfigProvider, NMessageProvider, NDialogProvider, dateZhCN, zhCN } from "naive-ui";
import AppShell from "@/components/app-shell.vue";

const themeOverrides = {
    common: {
        primaryColor: "#5B7FFF",
        primaryColorHover: "#7B95FF",
        primaryColorPressed: "#4A6AE0",
        primaryColorSuppl: "#7B95FF",
    },
};
</script>

<template>
    <NConfigProvider :locale="zhCN" :date-locale="dateZhCN" :theme-overrides="themeOverrides">
        <NMessageProvider>
            <NDialogProvider>
                <AppShell />
            </NDialogProvider>
        </NMessageProvider>
    </NConfigProvider>
</template>
