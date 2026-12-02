//! 系统菜单服务单元测试
//!
//! 覆盖审计字段 `created_by` 的名称回填：库中存用户 ID，
//! 读取时通过用户目录端口批量解析成显示名称回填 `created_by_name`。
//! 另含入参报文形状的约定：菜单字段与 `id` 同层（`#[serde(flatten)]`）。

use std::collections::HashMap;

use chrono::Utc;
use server_model::entities::{
    sea_orm_active_enums::{MenuType, Status},
    sys_menu::Model as SysMenuModel,
};

use super::input::UpdateMenuInput;
use super::ports::MockSysMenuRepositoryPort;
use super::service::{SysMenuService, TMenuService};
use crate::admin::helper::user_directory::MockUserDirectoryPort;

/// 更新菜单的报文里，菜单字段与 `id` **同层**（`#[serde(flatten)]`），不包在 `menu` 里。
///
/// web 端手写的 `api-doc/src/admin/menu.ts` 按这个形状发报文，改任何一边都要同时改另一边。
#[test]
fn update_menu_input_takes_flat_menu_fields() {
    let menu = serde_json::json!({
        "menu_type": "menu",
        "menu_name": "manage_menu",
        "route_name": "manage_menu",
        "route_path": "/manage/menu",
        "component": "view.manage_menu",
        "pid": "54",
        "sequence": 2,
        "status": "enabled",
        "constant": false,
    });

    let mut body = menu.clone();
    body["id"] = serde_json::json!(62);
    let input: UpdateMenuInput = serde_json::from_value(body).unwrap();
    assert_eq!(input.id, 62);
    assert_eq!(input.menu.menu_name, "manage_menu");
    assert_eq!(input.menu.pid, "54");

    // 嵌套写法（`{"id": .., "menu": {..}}`）解不出来：展平后缺 `menu_type` 等必填字段
    let nested = serde_json::json!({ "id": 62, "menu": menu });
    assert!(serde_json::from_value::<UpdateMenuInput>(nested).is_err());
}

/// 构造菜单模型
fn menu(id: i32, pid: &str, created_by: &str) -> SysMenuModel {
    SysMenuModel {
        id,
        menu_type: MenuType::Menu,
        menu_name: format!("菜单{id}"),
        icon_type: None,
        icon: None,
        route_name: format!("route_{id}"),
        route_path: format!("/menu-{id}"),
        component: "layout.base".to_string(),
        path_param: None,
        status: Status::Enabled,
        active_menu: None,
        hide_in_menu: None,
        pid: pid.to_string(),
        sequence: id,
        i18n_key: None,
        keep_alive: None,
        constant: false,
        href: None,
        multi_tab: None,
        created_at: Utc::now().naive_utc(),
        created_by: created_by.to_string(),
        updated_at: None,
        updated_by: None,
    }
}

#[tokio::test]
async fn get_menu_list_fills_created_by_name_in_batch() {
    let mut menu_repo = MockSysMenuRepositoryPort::new();
    let mut user_directory = MockUserDirectoryPort::new();

    menu_repo
        .expect_find_all_menus()
        .times(1)
        .returning(|| Ok(vec![menu(1, "0", "7"), menu(2, "1", "-1")]));
    user_directory
        .expect_find_display_names()
        .withf(|user_ids| user_ids == ["7".to_string(), "-1".to_string()])
        .times(1)
        .returning(|_| Ok(HashMap::from([("7".to_string(), "admin".to_string())])));

    let service = SysMenuService::new(Box::new(menu_repo), Box::new(user_directory));
    let trees = service.get_menu_list().await.unwrap();

    let root = &trees[0];
    assert_eq!(root.created_by, "7");
    assert_eq!(root.created_by_name.as_deref(), Some("admin"));
    let child = &root.children.as_ref().unwrap()[0];
    // 系统写入的审计值不是用户 ID，解析不到名称
    assert_eq!(child.created_by, "-1");
    assert_eq!(child.created_by_name, None);
}
