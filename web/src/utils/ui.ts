/**
 * 前台站统一的视觉 token 组合类（公开首页与工作台共用同一套设计 token）
 *
 * 设计稿的 token：主色 #2563EB（渐变到 #4F46E5）、正文 #111827 / 次级 #667085 /
 * 弱化 #98A2B3、分隔 #EEF2F7、卡片白底 20px 圆角 + `0 8px 30px rgba(15,23,42,.04)`、
 * 触摸目标 ≥ 44px。这里把常用组合收敛成常量，改一处就能统一全站，避免每个页面
 * 各写一份 `rounded-[20px] shadow-[...]` 之后慢慢漂移。
 *
 * 蓝色只做「面」（见 `src/style.css` 的 `--tpl-blue-fill`）：按钮、选中胶囊、图标底座、
 * 进度条与加载器统一用浅蓝 #3B82F6，文字一律用深灰 #111827 —— 蓝字与浅蓝填充同屏会
 * 出现两种蓝、显得不协调，深蓝 `--tpl-blue` 仅作设计稿 token 备查。
 */

/** 卡片：白底 + 20px 圆角 + 柔和投影 */
export const CARD_CLASS = "rounded-[20px] bg-white shadow-[0_8px_30px_rgba(15,23,42,0.04)]";

/** 可点卡片：按下时轻微缩放，与设计稿的点击反馈一致 */
export const CARD_TAP_CLASS = `${CARD_CLASS} tap transition-transform active:scale-[0.99]`;

/** 主按钮骨架：浅蓝纯色填充 + 柔和投影，移动端高度 44px、桌面端 48px。全站按钮一律扁平，
   渐变只留给登录页头部与品牌横幅，避免同类按钮忽扁忽透。 */
const BTN_PRIMARY_BASE_CLASS
    = "inline-flex min-h-11 items-center justify-center gap-1.5 rounded-xl bg-[#3B82F6] text-[14px] font-semibold text-white shadow-[0_8px_18px_rgba(59,130,246,0.22)] transition active:scale-[0.99] disabled:cursor-not-allowed disabled:bg-[#EFF1F5] disabled:text-[#9CA3AF] disabled:shadow-none lg:min-h-12";

/** 主按钮：撑满整行的蓝色主操作 */
export const BTN_PRIMARY_CLASS = `${BTN_PRIMARY_BASE_CLASS} w-full px-4`;

/** 主按钮（不撑满整行）：空态里的短按钮，宽度随内容 */
export const BTN_PRIMARY_INLINE_CLASS = `${BTN_PRIMARY_BASE_CLASS} px-5`;

/** 成功语义的绿色主按钮：形状与高度跟蓝色主按钮一致，只换语义色 */
const BTN_GREEN_BASE_CLASS
    = "inline-flex min-h-11 items-center justify-center gap-1.5 rounded-xl bg-[#16A34A] text-[14px] font-semibold text-white shadow-[0_8px_18px_rgba(22,163,74,0.2)] transition active:scale-[0.99] disabled:cursor-not-allowed disabled:bg-[#EFF1F5] disabled:text-[#9CA3AF] disabled:shadow-none lg:min-h-12";

/** 绿色主按钮：撑满整行（成功语义下的主操作） */
export const BTN_GREEN_CLASS = `${BTN_GREEN_BASE_CLASS} w-full px-4`;

/** 绿色主按钮（不撑满整行）：错误态里的短按钮，宽度随内容 */
export const BTN_GREEN_INLINE_CLASS = `${BTN_GREEN_BASE_CLASS} px-6`;

/** 绿色次按钮：白底绿描边，用于绿色主题页面的次要动作 */
export const BTN_GREEN_LINE_CLASS
    = "inline-flex min-h-11 w-full items-center justify-center gap-1.5 rounded-xl border border-[#86EFAC] bg-white px-4 text-[14px] font-semibold text-[#16A34A] shadow-[0_1px_2px_rgba(22,163,74,0.08)] transition hover:border-[#16A34A] hover:bg-[#F0FDF4] disabled:cursor-not-allowed disabled:text-[#9CA3AF] lg:min-h-12";

/** 次按钮：白底描边，深色文字（与主按钮同等高度） */
export const BTN_LINE_CLASS
    = "inline-flex min-h-11 w-full items-center justify-center gap-1.5 rounded-xl border border-[#D3DAE6] bg-white px-4 text-[14px] font-semibold text-[#111827] shadow-[0_1px_2px_rgba(15,23,42,0.05)] transition disabled:cursor-not-allowed disabled:text-[#9CA3AF] lg:min-h-12";

/** 弱按钮：白底浅描边 + 次级文字，用于「取消 / 返回」这类次要动作 */
export const BTN_GHOST_CLASS
    = "inline-flex min-h-11 w-full items-center justify-center gap-1.5 rounded-xl border border-[#E2E7EF] bg-white px-4 text-[14px] font-semibold text-[#667085] transition disabled:cursor-not-allowed disabled:text-[#9CA3AF] lg:min-h-12";

/** 灰底按钮：卡片内的行内操作 */
export const BTN_SOFT_CLASS
    = "inline-flex h-10 flex-1 items-center justify-center gap-1.5 rounded-xl bg-[#F3F4F6] text-[14px] font-semibold text-[#667085] transition active:scale-[0.98] disabled:text-[#9CA3AF]";

/** 危险按钮：浅红底 + 红字，用于「删除 / 撤销」这类不可逆操作 */
export const BTN_DANGER_CLASS
    = "inline-flex min-h-10 flex-1 items-center justify-center gap-1.5 rounded-xl bg-[#FEF2F2] text-[14px] font-semibold text-[#EF4444] transition active:scale-[0.98] disabled:text-[#9CA3AF]";

/** 紧凑按钮：卡片右上角的「⋯」类小按钮 */
export const BTN_COMPACT_CLASS
    = "inline-flex h-9 items-center justify-center gap-1 rounded-[10px] border border-[#D3DAE6] bg-white px-3 text-[12px] font-semibold text-[#111827] shadow-[0_1px_2px_rgba(15,23,42,0.05)] transition disabled:text-[#9CA3AF]";

/** 状态胶囊：22px 高、全圆角，四种语义色与公开页一致 */
const CHIP_CLASS = "inline-flex h-[22px] shrink-0 items-center gap-1 rounded-full px-2 text-[11px] font-semibold";
export const CHIP_BLUE_CLASS = `${CHIP_CLASS} bg-[#EFF6FF] text-[#111827]`;
export const CHIP_GREEN_CLASS = `${CHIP_CLASS} bg-[#ECFDF5] text-[#16A34A]`;
export const CHIP_AMBER_CLASS = `${CHIP_CLASS} bg-[#FFF8EB] text-[#B45309]`;
export const CHIP_RED_CLASS = `${CHIP_CLASS} bg-[#FEF2F2] text-[#EF4444]`;
export const CHIP_GRAY_CLASS = `${CHIP_CLASS} bg-[#F3F4F6] text-[#667085]`;
export const CHIP_PURPLE_CLASS = `${CHIP_CLASS} bg-[#F5F3FF] text-[#7C3AED]`;

/** 图标底座：40px 圆角方块，方形图标统一放在里面 */
const ICON_BOX_CLASS = "flex h-10 w-10 shrink-0 items-center justify-center rounded-xl";
export const ICON_BOX_BLUE_CLASS = `${ICON_BOX_CLASS} bg-[#EFF6FF] text-[#3B82F6]`;
export const ICON_BOX_GREEN_CLASS = `${ICON_BOX_CLASS} bg-[#ECFDF5] text-[#16A34A]`;
export const ICON_BOX_AMBER_CLASS = `${ICON_BOX_CLASS} bg-[#FFF8EB] text-[#B45309]`;
export const ICON_BOX_GRAY_CLASS = `${ICON_BOX_CLASS} bg-[#F3F4F6] text-[#667085]`;
export const ICON_BOX_PURPLE_CLASS = `${ICON_BOX_CLASS} bg-[#F5F3FF] text-[#7C3AED]`;

/** 区块小标题（「快捷操作」这类 14px 半粗标题） */
export const SECTION_TITLE_CLASS = "text-[14px] font-semibold text-[#111827]";

/** 页面主标题 / 次级说明 */
export const TITLE_CLASS = "text-[16px] font-semibold text-[#111827]";
export const SUBTITLE_CLASS = "text-[12px] text-[#98A2B3]";

/** 说明文字：居中、浅色、行距放松（空态与表单下方提示） */
export const HINT_CLASS = "text-center text-[12px] leading-relaxed text-[#98A2B3]";

/** 空态卡片：图标 + 标题 + 说明 + 可选按钮，居中排布 */
export const EMPTY_CARD_CLASS = `${CARD_CLASS} flex flex-col items-center px-5 py-8 text-center`;

/** 列表行：卡片内的标准行（左图标 + 中间信息 + 右侧操作） */
export const LIST_ROW_CLASS = "flex items-center gap-3 px-4 py-3.5";

/** 卡片内分隔线 */
export const DIVIDER_CLASS = "h-px w-full bg-[#EEF2F7]";

/* 页面底色统一由外壳的 `.tpl-ambient`（`App.vue` 里那张柔光光斑）提供：
   页面根节点不要再铺 `bg-[#F5F5F7]`，否则会盖住氛围底把整页压成纯灰。 */
