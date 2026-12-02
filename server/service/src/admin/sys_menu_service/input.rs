//! 系统菜单服务输入定义

use serde::Deserialize;
use server_model::entities::sea_orm_active_enums::{MenuType, Status};
use validator::Validate;

/// 菜单输入
#[derive(Deserialize, Validate)]
pub struct MenuInput {
    pub menu_type: MenuType,
    #[validate(length(
        min = 1,
        max = 100,
        message = "菜单名称不能为空，且长度不能超过 100 个字符"
    ))]
    pub menu_name: String,
    pub icon_type: Option<i32>,
    #[validate(length(max = 100, message = "图标不能超过 100 个字符"))]
    pub icon: Option<String>,
    #[validate(length(
        min = 1,
        max = 100,
        message = "路由名称不能为空，且长度不能超过 100 个字符"
    ))]
    pub route_name: String,
    #[validate(length(
        min = 1,
        max = 200,
        message = "路由路径不能为空，且长度不能超过 200 个字符"
    ))]
    pub route_path: String,
    #[validate(length(
        min = 1,
        max = 200,
        message = "组件路径不能为空，且长度不能超过 200 个字符"
    ))]
    pub component: String,
    #[validate(length(max = 100, message = "路径参数不能超过 100 个字符"))]
    pub path_param: Option<String>,
    pub status: Status,
    #[validate(length(max = 100, message = "激活菜单不能超过 100 个字符"))]
    pub active_menu: Option<String>,
    pub hide_in_menu: Option<bool>,
    #[validate(length(
        min = 1,
        max = 50,
        message = "父级 ID 不能为空，且长度不能超过 50 个字符"
    ))]
    pub pid: String,
    pub sequence: i32,
    #[validate(length(max = 100, message = "i18n 键不能超过 100 个字符"))]
    pub i18n_key: Option<String>,
    pub keep_alive: Option<bool>,
    pub constant: bool,
    #[validate(length(max = 200, message = "链接地址不能超过 200 个字符"))]
    pub href: Option<String>,
    pub multi_tab: Option<bool>,
}

/// 更新菜单输入
#[derive(Deserialize, Validate)]
pub struct UpdateMenuInput {
    pub id: i32,
    #[serde(flatten)]
    pub menu: MenuInput,
}
