pub use customer_api::{get_customer, list_customers, update_customer_status};
pub use dashboard_api::{get_dashboard_realtime, get_dashboard_stats};
pub use scheduled_task_api::list_scheduled_task_records;
pub use sys_access_key_api::{create_access_key, delete_access_key, get_paginated_access_keys};
pub use sys_authentication_api::SysAuthenticationApi;
pub use sys_domain_api::{
    create_domain, delete_domain, get_domain, get_paginated_domains, update_domain,
};
pub use sys_endpoint_api::SysEndpointApi;
pub use sys_login_log_api::SysLoginLogApi;
pub use sys_menu_api::SysMenuApi;
pub use sys_operation_log_api::SysOperationLogApi;
pub use sys_organization_api::SysOrganizationApi;
pub use sys_role_api::{create_role, delete_role, get_paginated_roles, get_role, update_role};
pub use sys_user_api::{
    add_policies, create_user, delete_user, get_all_users, get_paginated_users, get_user,
    remove_policies, update_user,
};
pub use system_config_api::{get_system_config, update_system_config};
pub use system_log_api::SystemLogApi;

mod customer_api;
mod dashboard_api;
mod scheduled_task_api;
mod sys_access_key_api;
mod sys_authentication_api;
mod sys_domain_api;
mod sys_endpoint_api;
mod sys_login_log_api;
mod sys_menu_api;
mod sys_operation_log_api;
mod sys_organization_api;
mod sys_role_api;
mod sys_user_api;
mod system_config_api;
mod system_log_api;

/// 生成管理后台开放接口文档
///
/// 覆盖系统管理（用户、角色、菜单、域、端点、访问密钥、日志）与用户运营模块。
pub fn openapi() -> utoipa::openapi::OpenApi {
    use utoipa::OpenApi;

    let mut doc = customer_api::openapi::CustomerOpenApi::openapi();
    doc.merge(dashboard_api::openapi::DashboardOpenApi::openapi());
    doc.merge(system_config_api::openapi::openapi());
    doc.merge(scheduled_task_api::openapi::ScheduledTaskOpenApi::openapi());
    doc.merge(sys_access_key_api::openapi::AccessKeyOpenApi::openapi());
    doc.merge(sys_domain_api::openapi::DomainOpenApi::openapi());
    doc.merge(sys_role_api::openapi::RoleOpenApi::openapi());
    doc.merge(sys_user_api::openapi::UserOpenApi::openapi());
    doc
}
