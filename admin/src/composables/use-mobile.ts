import { onMounted, onUnmounted, ref } from "vue";

const MOBILE_MAX_WIDTH = 767;

/** 响应式断点：与样式表中的移动端断点保持一致。 */
export function useIsMobile(maxWidth = MOBILE_MAX_WIDTH) {
    const queryText = `(max-width: ${maxWidth}px)`;
    const isMobile = ref(typeof window !== "undefined" && window.matchMedia(queryText).matches);
    let query: MediaQueryList | undefined;

    function sync() {
        if (query) isMobile.value = query.matches;
    }

    onMounted(() => {
        query = window.matchMedia(queryText);
        sync();
        query.addEventListener("change", sync);
    });

    onUnmounted(() => {
        query?.removeEventListener("change", sync);
    });

    return isMobile;
}
