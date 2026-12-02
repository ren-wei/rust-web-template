import { defineStore } from "pinia";
import { ref } from "vue";

export const useTopNavStore = defineStore("topNav", () => {
    // 标题
    const title = ref("工作台");

    // 左侧配置
    const leftIcon = ref<string | null>("wap-nav"); // 自定义图标
    const showBack = ref(false); // 显示返回按钮

    // 右侧配置
    const rightIcon = ref<string | null>(null); // 自定义图标
    const showAvatar = ref(true); // 显示头像

    // 回调函数
    const onLeftClick = ref<(() => void) | null>(null);
    const onBackClick = ref<(() => void) | null>(null);
    const onRightClick = ref<(() => void) | null>(null);
    const onAvatarClick = ref<(() => void) | null>(null);

    // 设置标题
    const setTitle = (newTitle: string) => {
        title.value = newTitle;
    };

    // 设置左侧为菜单图标
    const setMenuMode = (onClick?: () => void) => {
        leftIcon.value = "wap-nav";
        showBack.value = false;
        onLeftClick.value = onClick || null;
    };

    // 设置左侧为返回按钮
    const setBackMode = (onClick?: () => void) => {
        leftIcon.value = null;
        showBack.value = true;
        onBackClick.value = onClick || null;
    };

    // 设置左侧为空
    const clearLeft = () => {
        leftIcon.value = null;
        showBack.value = false;
    };

    // 设置右侧为头像
    const setAvatarMode = (onClick?: () => void) => {
        rightIcon.value = null;
        showAvatar.value = true;
        onAvatarClick.value = onClick || null;
    };

    // 设置右侧为自定义图标
    const setRightIcon = (icon: string, onClick?: () => void) => {
        rightIcon.value = icon;
        showAvatar.value = false;
        onRightClick.value = onClick || null;
    };

    // 设置右侧为空
    const clearRight = () => {
        rightIcon.value = null;
        showAvatar.value = false;
    };

    // 重置为默认状态
    const reset = () => {
        title.value = "工作台";
        leftIcon.value = "wap-nav";
        showBack.value = false;
        rightIcon.value = null;
        showAvatar.value = true;
        onLeftClick.value = null;
        onBackClick.value = null;
        onRightClick.value = null;
        onAvatarClick.value = null;
    };

    return {
        title,
        leftIcon,
        showBack,
        rightIcon,
        showAvatar,
        onLeftClick,
        onBackClick,
        onRightClick,
        onAvatarClick,
        setTitle,
        setMenuMode,
        setBackMode,
        clearLeft,
        setAvatarMode,
        setRightIcon,
        clearRight,
        reset,
    };
});
