pub use customer_service::{
    CustomerError, CustomerRepositoryAdapter, CustomerRepositoryPort, CustomerService,
    TCustomerService, create_default_customer_service,
};
pub use scheduled_task_service::{
    ScheduledTaskError, ScheduledTaskRecordFilter, ScheduledTaskRecordOutput,
    ScheduledTaskRecordPageRequest, ScheduledTaskRecordService, ScheduledTaskRepositoryAdapter,
    ScheduledTaskRepositoryPort, TScheduledTaskRecordService,
    create_default_scheduled_task_record_service,
};
pub use server_model::entities::{
    prelude::{SysDomain, SysEndpoint, SysMenu, SysRole, SysUser},
    sys_access_key::Model as SysAccessKeyModel,
    sys_domain::Model as SysDomainModel,
    sys_endpoint::Model as SysEndpointModel,
    sys_menu::Model as SysMenuModel,
    sys_organization::Model as SysOrganizationModel,
    sys_role::Model as SysRoleModel,
};
pub use sys_access_key_service::input::{AccessKeyPageRequest, CreateAccessKeyInput};
pub use sys_access_key_service::output::SysAccessKeyOutput;
pub use sys_access_key_service::{
    AccessKeyError, SysAccessKeyRepositoryAdapter, SysAccessKeyRepositoryPort, SysAccessKeyService,
    TAccessKeyService, api_key_validate_listener, create_default_access_key_service,
};
pub use sys_auth_service::{
    AuthError, SysAuthRepositoryAdapter, SysAuthRepositoryPort, SysAuthService, TAuthService,
    auth_login_listener, create_default_auth_service, jwt_created_listener,
};
pub use sys_auth_service::{
    context::LoginContext,
    input::{LoginInput, RefreshTokenInput},
    output::{AuthOutput, UserInfoOutput, UserRoute, UserWithDomainAndOrgOutput},
};
pub use sys_authorization_service::input::{AssignPermissionDto, AssignRouteDto, AssignUserDto};
pub use sys_authorization_service::{
    AuthorizationError, SysAuthorizationRepositoryAdapter, SysAuthorizationRepositoryPort,
    SysAuthorizationService, TAuthorizationService, create_default_authorization_service,
};
pub use sys_domain_service::input::{CreateDomainInput, DomainPageRequest, UpdateDomainInput};
pub use sys_domain_service::output::{DomainOutput, SysDomainOutput};
pub use sys_domain_service::{
    DomainError, SysDomainRepositoryAdapter, SysDomainRepositoryPort, SysDomainService,
    TDomainService, create_default_domain_service,
};
pub use sys_login_log_service::input::{
    LoginLogExportRequest, LoginLogFilter, LoginLogPageRequest,
};
pub use sys_login_log_service::{
    LoginLogError, SysLoginLogModel, SysLoginLogRepositoryAdapter, SysLoginLogRepositoryPort,
    SysLoginLogService, TLoginLogService, create_default_login_log_service,
};
pub use sys_menu_service::input::{MenuInput, UpdateMenuInput};
pub use sys_menu_service::output::{MenuRoute, MenuTree, RouteMeta};
pub use sys_menu_service::{
    MenuError, SysMenuRepositoryAdapter, SysMenuRepositoryPort, SysMenuService, TMenuService,
    create_default_menu_service,
};
pub use sys_operation_log_service::input::{
    OperationLogExportRequest, OperationLogFilter, OperationLogPageRequest,
};
pub use sys_operation_log_service::{
    OperationLogError, SysOperationLogModel, SysOperationLogRepositoryAdapter,
    SysOperationLogRepositoryPort, SysOperationLogService, TOperationLogService,
    create_default_operation_log_service, sys_operation_log_listener,
};
pub use sys_organization_service::input::OrganizationPageRequest;
pub use sys_organization_service::{
    OrganizationError, SysOrganizationRepositoryAdapter, SysOrganizationRepositoryPort,
    SysOrganizationService, TOrganizationService, create_default_organization_service,
};
pub use sys_role_service::input::{CreateRoleInput, RolePageRequest, UpdateRoleInput};
pub use sys_role_service::output::RoleOutput;
pub use sys_role_service::{
    RoleError, SysRoleRepositoryAdapter, SysRoleRepositoryPort, SysRoleService, TRoleService,
    create_default_role_service,
};
pub use sys_user_service::input::{CreateSysUserInput, SysUserPageRequest, UpdateSysUserInput};
pub use sys_user_service::output::{UserRoleOutput, UserWithoutPassword};
pub use sys_user_service::{
    SysUserRepositoryAdapter, SysUserRepositoryPort, SysUserService, TUserService, UserError,
    create_default_user_service,
};
pub use system_config_service::{
    AdminSystemConfigRepositoryAdapter, SystemConfigError, SystemConfigRepositoryPort,
    SystemConfigRow, SystemConfigService, TSystemConfigService,
    create_default_system_config_service,
};
pub use system_log_service::input::SystemLogQuery;
pub use system_log_service::output::{SystemLogEntry, SystemLogPage};
pub use system_log_service::{
    JournalReaderPort, JournalRecord, JournalRequest, JournalctlAdapter, SystemLogError,
    SystemLogService, TSystemLogService, create_default_system_log_service,
};

pub(crate) mod helper;
pub use dashboard_service::{
    DashboardCachePort, DashboardCumulativeKpiOutput, DashboardCurrentKpiOutput, DashboardError,
    DashboardHealthOutput, DashboardHealthServiceType, DashboardHealthStatus, DashboardKpiOutput,
    DashboardRealtimeOutput, DashboardRealtimeStatus, DashboardRepositoryPort, DashboardService,
    DashboardStatsData, DashboardStatsOutput, DashboardStatsRequest, DashboardTrendOutput,
    TDashboardService, create_default_dashboard_service,
};
pub use sys_endpoint_service::input::EndpointPageRequest;
pub use sys_endpoint_service::output::EndpointTree;
pub use sys_endpoint_service::{
    EndpointError, SysEndpointRepositoryAdapter, SysEndpointRepositoryPort, SysEndpointService,
    TEndpointService, create_default_endpoint_service,
};

pub mod customer_service;
pub mod dashboard_service;
pub mod scheduled_task_service;
mod sys_access_key_service;
mod sys_auth_service;
mod sys_authorization_service;
mod sys_domain_service;
mod sys_endpoint_service;
mod sys_login_log_service;
mod sys_menu_service;
mod sys_operation_log_service;
mod sys_organization_service;
mod sys_role_service;
mod sys_user_service;
pub mod system_config_service;
mod system_log_service;

mod event_handlers;
mod events;
