<script setup lang="ts">
import {
    NAlert, NButton, NCard, NForm, NFormItem, NInput, NInputNumber, NSpin, NSwitch, NTag,
} from "naive-ui";
import { computed, onMounted, reactive, ref } from "vue";
import { SystemConfigApi } from "api-doc";
import PageHeader from "@/parts/shared/components/page-header.vue";
import { fmtTime } from "@/parts/shared/utils/format";

type Item = SystemConfigApi.SystemConfigItemResponse;

const loading = ref(false);
const saving = ref(false);
const items = ref<Item[]>([]);
/** 表单值：key → 输入框里的字符串（提交时按项类型原样传给接口，统一按字符串存库） */
const form = reactive<Record<string, string>>({});

const reviewAlertEmails = computed(() => {
    const raw = form["template.review_alert_emails"] ?? "";
    return raw
        .split(/[,，]/)
        .map(item => item.trim())
        .filter(Boolean);
});

const reviewAlertEmailInvalid = computed(() => {
    const seen = new Set<string>();
    return reviewAlertEmails.value.some((email) => {
        const key = email.toLowerCase();
        const invalid = !/^[^\s@]+@[^\s@]+\.[^\s@]+$/.test(email) || seen.has(key);
        seen.add(key);
        return invalid;
    });
});

async function load() {
    loading.value = true;
    try {
        const res = await SystemConfigApi.getSystemConfig();
        items.value = res?.items ?? [];
        for (const item of items.value) {
            form[item.key] = item.value || item.defaultValue;
        }
    } catch {
        // 拦截器已提示
    } finally {
        loading.value = false;
    }
}

async function save() {
    const payload = items.value.map((item) => ({ key: item.key, value: (form[item.key] ?? "").trim() }));
    if (payload.length === 0) {
        window.$message?.warning("没有可保存的配置项");
        return;
    }

    saving.value = true;
    try {
        const res = await SystemConfigApi.updateSystemConfig({ items: payload });
        items.value = res?.items ?? items.value;
        // 文本项会被后端规范化（如 JSON、邮箱列表），用返回值回填，避免页面与库里不一致
        for (const item of items.value) {
            form[item.key] = item.value;
        }
        window.$message?.success("系统配置已保存");
    } catch {
        // 拦截器已提示
    } finally {
        saving.value = false;
    }
}

onMounted(load);
</script>

<template>
    <NCard>
        <PageHeader
            title="系统配置"
            desc="全局参数：白名单由后端定义并校验，保存时统一规范化。数值类改动立即生效，影响任务节奏的项在下一次调度时生效。"
        >
            <template #actions>
                <NButton type="primary" :loading="saving" :disabled="loading" @click="save">保存</NButton>
            </template>
        </PageHeader>

        <NSpin :show="loading">
            <div class="max-w-[760px] py-2">
                <NForm label-placement="top">
                    <NFormItem v-for="item in items" :key="item.key" :label="item.description || item.key">
                        <div class="w-full">
                            <!-- 开关项：值只有 true / false，保存后立即生效 -->
                            <NSwitch
                                v-if="item.isBool"
                                :value="form[item.key] === 'true'"
                                @update:value="(value: boolean) => (form[item.key] = value ? 'true' : 'false')"
                            >
                                <template #checked>已开启</template>
                                <template #unchecked>已关闭</template>
                            </NSwitch>
                            <!-- 文本项（JSON、邮箱列表等）：保存时由后端校验并规范化 -->
                            <NInput
                                v-else-if="item.isText"
                                v-model:value="form[item.key]"
                                type="textarea"
                                :rows="3"
                                :placeholder="item.defaultValue"
                                class="font-mono text-[13px]"
                            />
                            <!-- 整数项：数字输入框 + 单位 -->
                            <NInputNumber
                                v-else
                                :value="Number(form[item.key])"
                                :min="1"
                                :precision="0"
                                style="width: 220px"
                                @update:value="(value: number | null) => (form[item.key] = value === null ? '' : String(value))"
                            >
                                <template v-if="item.unit" #suffix>{{ item.unit }}</template>
                            </NInputNumber>

                            <p class="mt-1 text-xs text-[#8a8f99]">
                                <span class="font-mono">{{ item.key }}</span>
                                · 默认 <span class="font-mono">{{ item.defaultValue }}</span><template v-if="item.unit">{{ item.unit }}</template>
                                · 最近更新 {{ fmtTime(item.updatedAt) }}
                            </p>
                            <p v-if="item.key === 'template.review_alert_emails'" class="mt-1 flex items-center gap-2 text-xs">
                                <NTag size="small" :type="reviewAlertEmailInvalid ? 'error' : 'success'" :bordered="false">
                                    已解析 {{ reviewAlertEmails.length }} 个邮箱
                                </NTag>
                                <span class="text-[#8a8f99]">留空表示不发送；重复或格式错误会在保存时被拒绝。</span>
                            </p>
                        </div>
                    </NFormItem>
                </NForm>

                <NAlert v-if="items.length === 0 && !loading" type="warning" :show-icon="false" class="text-xs">
                    暂无可维护的配置项。
                </NAlert>
            </div>
        </NSpin>
    </NCard>
</template>
