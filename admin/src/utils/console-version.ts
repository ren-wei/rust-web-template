const BADGE_LABEL_STYLE = [
    "display: inline-block",
    "box-sizing: border-box",
    "height: 20px",
    "padding: 0 7px",
    "border-radius: 3px 0 0 3px",
    "background: linear-gradient(180deg, rgba(187, 187, 187, 0.1), rgba(0, 0, 0, 0.1)), #555",
    "color: #fff",
    "font-family: Verdana, Geneva, DejaVu Sans, sans-serif",
    "font-size: 11px",
    "font-weight: 400",
    "line-height: 20px",
    "text-shadow: 0 1px 0 rgba(1, 1, 1, 0.1)",
].join(";");

const createBadgeValueStyle = (color: string): string => [
    "display: inline-block",
    "box-sizing: border-box",
    "height: 20px",
    "padding: 0 7px",
    "border-radius: 0 3px 3px 0",
    `background: linear-gradient(180deg, rgba(187, 187, 187, 0.1), rgba(0, 0, 0, 0.1)), ${color}`,
    "color: #fff",
    "font-family: Verdana, Geneva, DejaVu Sans, sans-serif",
    "font-size: 11px",
    "font-weight: 400",
    "line-height: 20px",
    "text-shadow: 0 1px 0 rgba(1, 1, 1, 0.1)",
    "margin-right: 8px",
].join(";");

const VERSION_VALUE_STYLE = createBadgeValueStyle("#4f7093");
const COMMIT_VALUE_STYLE = createBadgeValueStyle("#4d7b68");
const BUILD_VALUE_STYLE = createBadgeValueStyle("#7d6750");

/** 在浏览器控制台输出 shields.io 风格的版本、提交和构建时间徽标。 */
export const logVersionBadge = (): void => {
    // eslint-disable-next-line no-console
    console.info(
        `%cRust Web Template Admin%cv${__APP_VERSION__}%cgit%c${__APP_COMMIT__}%cbuild%c${__APP_BUILD_TIME__}`,
        BADGE_LABEL_STYLE,
        VERSION_VALUE_STYLE,
        BADGE_LABEL_STYLE,
        COMMIT_VALUE_STYLE,
        BADGE_LABEL_STYLE,
        BUILD_VALUE_STYLE,
    );
};
