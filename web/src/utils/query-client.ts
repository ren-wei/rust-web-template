import { QueryClient } from "@tanstack/vue-query";
import { ref } from "vue";

/** 全站共用的 QueryClient；退出登录时从这里统一清缓存 */
export const queryClient = new QueryClient();

/** 账号切换时自增，作为 `<keep-alive>` 的 key，让缓存的列表页整体重建 */
export const cacheEpoch = ref(0);

export function resetClientCache() {
    queryClient.clear();
    cacheEpoch.value += 1;
}
