import { createApp } from "vue";
import App from "./App.vue";
import router from "./router";
import pinia from "./stores";
import "./utils/interceptors.ts";
import { logVersionBadge } from "./utils/console-version.ts";
import "./style.css";

logVersionBadge();

const app = createApp(App);
app.use(pinia);
app.use(router);

// 等首次路由解析完成再挂载，避免后台布局在鉴权跳转前闪现。
void router.isReady().then(() => {
    app.mount("#app");
});
