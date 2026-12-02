import { onMounted, onUnmounted, ref } from "vue";

/** 与 Tailwind `lg` 断点保持一致，供需要切换交互方式的页面使用 */
export const useIsDesktop = (query = "(min-width: 1024px)") => {
    const isDesktop = ref(false);
    let media: MediaQueryList | null = null;

    const sync = (event?: MediaQueryListEvent) => {
        isDesktop.value = event ? event.matches : !!media?.matches;
    };

    onMounted(() => {
        media = window.matchMedia(query);
        sync();
        media.addEventListener("change", sync);
    });

    onUnmounted(() => {
        media?.removeEventListener("change", sync);
    });

    return isDesktop;
};
