/**
 * Mock 数据工具
 *
 * 用于后端业务 Admin API 尚未提供的模块（admin.md 中标注 [规划] 的页面）。
 * 页面通过 mockWait 模拟真实接口耗时，数据结构按产品文档约定。
 */

export function mockWait(ms = 350): Promise<void> {
    return new Promise((resolve) => setTimeout(resolve, ms));
}
