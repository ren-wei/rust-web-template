<script setup lang="ts">
import * as echarts from "echarts/core";
import { BarChart, LineChart } from "echarts/charts";
import {
    GridComponent,
    LegendComponent,
    TooltipComponent,
} from "echarts/components";
import type { EChartsCoreOption } from "echarts/core";
import { CanvasRenderer } from "echarts/renderers";
import { onBeforeUnmount, onMounted, ref, watch } from "vue";

echarts.use([
    BarChart,
    LineChart,
    GridComponent,
    LegendComponent,
    TooltipComponent,
    CanvasRenderer,
]);

const props = withDefaults(
    defineProps<{
        option: EChartsCoreOption;
        height?: string;
    }>(),
    { height: "240px" },
);

const el = ref<HTMLDivElement>();
let chart: ReturnType<typeof echarts.init> | null = null;
let observer: ResizeObserver | null = null;

function render() {
    if (chart) {
        chart.setOption(props.option, { notMerge: true });
    }
}

onMounted(() => {
    if (!el.value) {
        return;
    }
    chart = echarts.init(el.value);
    render();
    observer = new ResizeObserver(() => chart?.resize());
    observer.observe(el.value);
});

watch(() => props.option, render, { deep: true });

onBeforeUnmount(() => {
    observer?.disconnect();
    chart?.dispose();
    chart = null;
});
</script>

<template>
    <div ref="el" class="w-full" :style="{ height }" />
</template>
