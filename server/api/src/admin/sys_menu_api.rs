//! 系统菜单 API

use std::sync::Arc;

use axum::{Extension, extract::Path};
use serde::{Deserialize, Serialize};
use server_core::web::{auth::User, error::AppError, res::Res, validator::ValidatedForm};
use server_model::entities::sea_orm_active_enums::{MenuType, Status};
use server_service::admin::{MenuInput, SysMenuService, TMenuService, UpdateMenuInput};
use validator::Validate;

use crate::util::local_millis;

// ==================== 请求定义 ====================

/// 菜单字段（更新菜单时与 `id` 同层，`#[serde(flatten)]`）
#[derive(Debug, Deserialize, Validate)]
pub struct MenuFieldsRequest {
    /// 菜单类型
    pub menu_type: MenuType,
    /// 菜单名称
    #[validate(length(
        min = 1,
        max = 100,
        message = "菜单名称不能为空，且长度不能超过 100 个字符"
    ))]
    pub menu_name: String,
    /// 图标类型
    pub icon_type: Option<i32>,
    /// 图标
    #[validate(length(max = 100, message = "图标不能超过 100 个字符"))]
    pub icon: Option<String>,
    /// 路由名称
    #[validate(length(
        min = 1,
        max = 100,
        message = "路由名称不能为空，且长度不能超过 100 个字符"
    ))]
    pub route_name: String,
    /// 路由路径
    #[validate(length(
        min = 1,
        max = 200,
        message = "路由路径不能为空，且长度不能超过 200 个字符"
    ))]
    pub route_path: String,
    /// 组件路径
    #[validate(length(
        min = 1,
        max = 200,
        message = "组件路径不能为空，且长度不能超过 200 个字符"
    ))]
    pub component: String,
    /// 路径参数
    #[validate(length(max = 100, message = "路径参数不能超过 100 个字符"))]
    pub path_param: Option<String>,
    /// 状态
    pub status: Status,
    /// 激活菜单
    #[validate(length(max = 100, message = "激活菜单不能超过 100 个字符"))]
    pub active_menu: Option<String>,
    /// 是否在菜单中隐藏
    pub hide_in_menu: Option<bool>,
    /// 父级 ID
    #[validate(length(
        min = 1,
        max = 50,
        message = "父级 ID 不能为空，且长度不能超过 50 个字符"
    ))]
    pub pid: String,
    /// 排序
    pub sequence: i32,
    /// i18n 键
    #[validate(length(max = 100, message = "i18n 键不能超过 100 个字符"))]
    pub i18n_key: Option<String>,
    /// 是否缓存
    pub keep_alive: Option<bool>,
    /// 是否常量路由
    pub constant: bool,
    /// 链接地址
    #[validate(length(max = 200, message = "链接地址不能超过 200 个字符"))]
    pub href: Option<String>,
    /// 是否多标签
    pub multi_tab: Option<bool>,
}

impl From<MenuFieldsRequest> for MenuInput {
    fn from(request: MenuFieldsRequest) -> Self {
        Self {
            menu_type: request.menu_type,
            menu_name: request.menu_name,
            icon_type: request.icon_type,
            icon: request.icon,
            route_name: request.route_name,
            route_path: request.route_path,
            component: request.component,
            path_param: request.path_param,
            status: request.status,
            active_menu: request.active_menu,
            hide_in_menu: request.hide_in_menu,
            pid: request.pid,
            sequence: request.sequence,
            i18n_key: request.i18n_key,
            keep_alive: request.keep_alive,
            constant: request.constant,
            href: request.href,
            multi_tab: request.multi_tab,
        }
    }
}

/// 更新菜单
#[derive(Debug, Deserialize, Validate)]
pub struct UpdateMenuRequest {
    /// 菜单 ID
    pub id: i32,
    #[serde(flatten)]
    #[validate(nested)]
    pub menu: MenuFieldsRequest,
}

impl From<UpdateMenuRequest> for UpdateMenuInput {
    fn from(request: UpdateMenuRequest) -> Self {
        Self {
            id: request.id,
            menu: request.menu.into(),
        }
    }
}

// ==================== 响应定义 ====================

/// 菜单响应（后台菜单详情）
#[derive(Debug, Serialize)]
pub struct SysMenuResponse {
    /// 菜单ID
    pub id: i32,
    /// 菜单类型
    pub menu_type: MenuType,
    /// 菜单名称
    pub menu_name: String,
    /// 图标类型
    pub icon_type: Option<i32>,
    /// 图标
    pub icon: Option<String>,
    /// 路由名称
    pub route_name: String,
    /// 路由路径
    pub route_path: String,
    /// 组件路径
    pub component: String,
    /// 路径参数
    pub path_param: Option<String>,
    /// 状态
    pub status: Status,
    /// 激活菜单
    pub active_menu: Option<String>,
    /// 是否在菜单中隐藏
    pub hide_in_menu: Option<bool>,
    /// 父级 ID
    pub pid: String,
    /// 排序
    pub sequence: i32,
    /// i18n 键
    pub i18n_key: Option<String>,
    /// 是否缓存
    pub keep_alive: Option<bool>,
    /// 是否常量路由
    pub constant: bool,
    /// 链接地址
    pub href: Option<String>,
    /// 是否多标签
    pub multi_tab: Option<bool>,
    /// 创建时间（毫秒时间戳）
    pub created_at: u64,
    /// 创建人用户ID
    pub created_by: String,
    /// 更新时间（毫秒时间戳）
    pub updated_at: Option<u64>,
    /// 更新人用户ID
    pub updated_by: Option<String>,
}

impl From<server_service::admin::SysMenuModel> for SysMenuResponse {
    fn from(model: server_service::admin::SysMenuModel) -> Self {
        Self {
            id: model.id,
            menu_type: model.menu_type,
            menu_name: model.menu_name,
            icon_type: model.icon_type,
            icon: model.icon,
            route_name: model.route_name,
            route_path: model.route_path,
            component: model.component,
            path_param: model.path_param,
            status: model.status,
            active_menu: model.active_menu,
            hide_in_menu: model.hide_in_menu,
            pid: model.pid,
            sequence: model.sequence,
            i18n_key: model.i18n_key,
            keep_alive: model.keep_alive,
            constant: model.constant,
            href: model.href,
            multi_tab: model.multi_tab,
            created_at: local_millis(model.created_at),
            created_by: model.created_by,
            updated_at: model.updated_at.map(local_millis),
            updated_by: model.updated_by,
        }
    }
}

/// 菜单树节点响应
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MenuTreeResponse {
    /// 菜单ID
    pub id: i32,
    /// 父级 ID
    pub pid: String,
    /// 菜单类型
    pub menu_type: MenuType,
    /// 菜单名称
    pub menu_name: String,
    /// 图标类型
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon_type: Option<i32>,
    /// 图标
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
    /// 路由名称
    pub route_name: String,
    /// 路由路径
    pub route_path: String,
    /// 组件路径
    pub component: String,
    /// 路径参数
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path_param: Option<String>,
    /// 状态
    pub status: Status,
    /// 激活菜单
    #[serde(skip_serializing_if = "Option::is_none")]
    pub active_menu: Option<String>,
    /// 是否在菜单中隐藏
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hide_in_menu: Option<bool>,
    /// 排序
    pub sequence: i32,
    /// i18n 键
    #[serde(skip_serializing_if = "Option::is_none")]
    pub i18n_key: Option<String>,
    /// 是否缓存
    #[serde(skip_serializing_if = "Option::is_none")]
    pub keep_alive: Option<bool>,
    /// 是否常量路由
    pub constant: bool,
    /// 链接地址
    #[serde(skip_serializing_if = "Option::is_none")]
    pub href: Option<String>,
    /// 是否多标签
    #[serde(skip_serializing_if = "Option::is_none")]
    pub multi_tab: Option<bool>,
    /// 创建时间（毫秒时间戳）
    pub created_at: u64,
    /// 创建人用户ID
    pub created_by: String,
    /// 创建人显示名称；`created_by` 存的是用户 ID，未登记（如系统写入）时为空
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_by_name: Option<String>,
    /// 更新时间（毫秒时间戳）
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<u64>,
    /// 更新人用户ID
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_by: Option<String>,
    /// 子菜单
    #[serde(skip_serializing_if = "Option::is_none")]
    pub children: Option<Vec<MenuTreeResponse>>,
}

impl From<server_service::admin::MenuTree> for MenuTreeResponse {
    fn from(tree: server_service::admin::MenuTree) -> Self {
        Self {
            id: tree.id,
            pid: tree.pid,
            menu_type: tree.menu_type,
            menu_name: tree.menu_name,
            icon_type: tree.icon_type,
            icon: tree.icon,
            route_name: tree.route_name,
            route_path: tree.route_path,
            component: tree.component,
            path_param: tree.path_param,
            status: tree.status,
            active_menu: tree.active_menu,
            hide_in_menu: tree.hide_in_menu,
            sequence: tree.sequence,
            i18n_key: tree.i18n_key,
            keep_alive: tree.keep_alive,
            constant: tree.constant,
            href: tree.href,
            multi_tab: tree.multi_tab,
            created_at: tree.created_at,
            created_by: tree.created_by,
            created_by_name: tree.created_by_name,
            updated_at: tree.updated_at,
            updated_by: tree.updated_by,
            children: tree
                .children
                .map(|children| children.into_iter().map(Into::into).collect()),
        }
    }
}

/// 路由元信息响应
#[derive(Debug, Serialize)]
pub struct RouteMetaResponse {
    /// 标题
    pub title: String,
    /// i18n 键
    #[serde(skip_serializing_if = "Option::is_none", rename = "i18nKey")]
    pub i18n_key: Option<String>,
    /// 是否缓存
    #[serde(skip_serializing_if = "Option::is_none", rename = "keepAlive")]
    pub keep_alive: Option<bool>,
    /// 是否常量路由
    pub constant: bool,
    /// 图标
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
    /// 排序
    pub order: i32,
    /// 外链地址
    #[serde(skip_serializing_if = "Option::is_none")]
    pub href: Option<String>,
    /// 是否在菜单中隐藏
    #[serde(skip_serializing_if = "Option::is_none", rename = "hideInMenu")]
    pub hide_in_menu: Option<bool>,
    /// 激活菜单
    #[serde(skip_serializing_if = "Option::is_none", rename = "activeMenu")]
    pub active_menu: Option<String>,
    /// 是否多标签
    #[serde(skip_serializing_if = "Option::is_none", rename = "multiTab")]
    pub multi_tab: Option<bool>,
}

impl From<server_service::admin::RouteMeta> for RouteMetaResponse {
    fn from(meta: server_service::admin::RouteMeta) -> Self {
        Self {
            title: meta.title,
            i18n_key: meta.i18n_key,
            keep_alive: meta.keep_alive,
            constant: meta.constant,
            icon: meta.icon,
            order: meta.order,
            href: meta.href,
            hide_in_menu: meta.hide_in_menu,
            active_menu: meta.active_menu,
            multi_tab: meta.multi_tab,
        }
    }
}

/// 菜单路由响应
#[derive(Debug, Serialize)]
pub struct MenuRouteResponse {
    /// 路由名称
    pub name: String,
    /// 路由路径
    pub path: String,
    /// 组件路径
    pub component: String,
    /// 元数据
    pub meta: RouteMetaResponse,
    /// 子路由
    #[serde(skip_serializing_if = "Option::is_none")]
    pub children: Option<Vec<MenuRouteResponse>>,
    /// 菜单 ID
    pub id: i32,
    /// 父级 ID
    pub pid: String,
}

impl From<server_service::admin::MenuRoute> for MenuRouteResponse {
    fn from(route: server_service::admin::MenuRoute) -> Self {
        Self {
            name: route.name,
            path: route.path,
            component: route.component,
            meta: route.meta.into(),
            children: route
                .children
                .map(|children| children.into_iter().map(Into::into).collect()),
            id: route.id,
            pid: route.pid,
        }
    }
}

// ==================== 接口 ====================

pub struct SysMenuApi;

impl SysMenuApi {
    /// 菜单树
    pub async fn tree_menu(
        Extension(service): Extension<Arc<SysMenuService>>,
    ) -> Result<Res<Vec<MenuTreeResponse>>, AppError> {
        let trees = service.tree_menu().await?;

        Ok(Res::new_data(trees.into_iter().map(Into::into).collect()))
    }

    /// 菜单列表
    pub async fn get_menu_list(
        Extension(service): Extension<Arc<SysMenuService>>,
    ) -> Result<Res<Vec<MenuTreeResponse>>, AppError> {
        let menus = service.get_menu_list().await?;

        Ok(Res::new_data(menus.into_iter().map(Into::into).collect()))
    }

    /// 常量路由
    pub async fn get_constant_routes(
        Extension(service): Extension<Arc<SysMenuService>>,
    ) -> Result<Res<Vec<MenuRouteResponse>>, AppError> {
        let routes = service.get_constant_routes().await?;

        Ok(Res::new_data(routes.into_iter().map(Into::into).collect()))
    }

    /// 菜单详情
    pub async fn get_menu(
        Path(id): Path<i32>,
        Extension(service): Extension<Arc<SysMenuService>>,
    ) -> Result<Res<SysMenuResponse>, AppError> {
        let menu = service.get_menu(id).await?;

        Ok(Res::new_data(menu.into()))
    }

    /// 更新菜单
    pub async fn update_menu(
        Extension(service): Extension<Arc<SysMenuService>>,
        Extension(user): Extension<User>,
        ValidatedForm(input): ValidatedForm<UpdateMenuRequest>,
    ) -> Result<Res<SysMenuResponse>, AppError> {
        let menu = service.update_menu(input.into(), user).await?;

        Ok(Res::new_data(menu.into()))
    }

    /// 角色已授权的菜单 ID
    pub async fn get_auth_routes(
        Path(role_id): Path<String>,
        Extension(service): Extension<Arc<SysMenuService>>,
        Extension(user): Extension<User>,
    ) -> Result<Res<Vec<i32>>, AppError> {
        service
            .get_menu_ids_by_role_id(role_id, user.domain())
            .await
            .map(Res::new_data)
            .map_err(Into::into)
    }
}
