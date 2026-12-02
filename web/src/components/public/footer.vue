<script setup lang="ts">
const features = [
    { title: "功能介绍", href: "/#features" },
    { title: "使用流程", href: "/#workflow" },
    { title: "开发者控制台", href: "/dashboard" },
];

const support = [
    { title: "登录", href: "/auth/login" },
    { title: "注册", href: "/auth/login?tab=register" },
];
</script>

<template>
    <footer class="footer bg-gray-900 text-white pt-12 pb-6 px-6">
        <div class="footer-content mx-auto flex max-w-[1200px] flex-col justify-between gap-8 sm:gap-12 md:flex-row">
            <div class="footer-brand max-w-[300px]">
                <span class="footer-logo text-xl font-bold text-white">Rust Web Template</span>
                <p class="footer-desc text-gray-400 text-sm mt-3">
                    Rust + Vue 全栈业务模板，把账号、权限、配置与审计这些通用能力一次配齐。
                </p>
            </div>
            <div class="footer-links grid grid-cols-2 gap-8 sm:flex sm:gap-16">
                <div class="footer-column">
                    <h4 class="footer-title text-white text-sm mb-4">产品</h4>
                    <a
                        v-for="item in features"
                        :key="item.title"
                        :href="item.href"
                        class="footer-link block text-gray-400 no-underline text-sm mb-3 hover:text-white"
                    >
                        {{ item.title }}
                    </a>
                </div>
                <div class="footer-column">
                    <h4 class="footer-title text-white text-sm mb-4">开始使用</h4>
                    <a
                        v-for="item in support"
                        :key="item.title"
                        :href="item.href"
                        class="footer-link block text-gray-400 no-underline text-sm mb-3 hover:text-white"
                    >
                        {{ item.title }}
                    </a>
                </div>
                <div class="footer-column">
                    <h4 class="footer-title text-white text-sm mb-4">联系方式</h4>
                    <a href="mailto:support@example.com" class="footer-link block text-gray-400 no-underline text-sm mb-3 hover:text-white">
                        support@example.com
                    </a>
                </div>
            </div>
        </div>
        <div class="footer-bottom mx-auto mt-8 max-w-[1200px] border-t border-gray-700 pt-6 text-center">
            <p class="text-xs text-gray-500">© 2026 Rust Web Template. All rights reserved. 安全 · 稳定 · 快速</p>
            <!-- 上线前替换为真实备案号，并保留指向工信部网站的链接 -->
            <a
                href="https://beian.miit.gov.cn/"
                target="_blank"
                rel="noopener noreferrer"
                class="mt-2 inline-block text-xs text-gray-500 no-underline transition hover:text-gray-300"
            >
                XICP备00000000号-1
            </a>
        </div>
    </footer>
</template>
