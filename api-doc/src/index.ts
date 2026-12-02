export * as AuthenticationApi from "./admin/authentication";
export * as EndpointApi from "./admin/endpoint";
export * as LoginLogApi from "./admin/login-log";
export * as MenuApi from "./admin/menu";
export * as OperationLogApi from "./admin/operation-log";
export * as OrganizationApi from "./admin/organization";
export * as SystemLogApi from "./admin/system-log";

// 导出 axios 实例，供外部添加拦截器
export { axiosInstance } from "./base";


// 以下由 scripts/generate.ts 自动生成
export * as AccessKeyApi from "./admin/access-key";
export * as CustomerApi from "./admin/customer";
export * as DashboardApi from "./admin/dashboard";
export * as DomainApi from "./admin/domain";
export * as RoleApi from "./admin/role";
export * as ScheduledTaskApi from "./admin/scheduled-task";
export * as SystemConfigApi from "./admin/system-config";
export * as UserApi from "./admin/user";
export * as AppAccountApi from "./app/account";
export * as AppAuthApi from "./app/auth";
