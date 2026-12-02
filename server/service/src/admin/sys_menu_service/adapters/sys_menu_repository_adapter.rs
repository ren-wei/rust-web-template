//! 系统菜单仓库适配器
//! 使用 SeaORM 实现系统菜单的数据库操作

use async_trait::async_trait;
use chrono::Local;
use sea_orm::{ActiveModelTrait, ColumnTrait, Condition, EntityTrait, QueryFilter, Set};
use server_model::entities::{
    prelude::{SysMenu, SysRoleMenu},
    sea_orm_active_enums::Status,
    sys_menu::{ActiveModel as SysMenuActiveModel, Column as SysMenuColumn, Model as SysMenuModel},
    sys_role_menu::Column as SysRoleMenuColumn,
};

use crate::admin::sys_menu_service::input::UpdateMenuInput;
use crate::{
    admin::sys_menu_service::{errors::MenuError, ports::SysMenuRepositoryPort},
    db_helper,
};

/// 系统菜单仓库适配器
#[derive(Clone)]
pub struct SysMenuRepositoryAdapter;

impl SysMenuRepositoryAdapter {
    /// 创建新的系统菜单仓库适配器
    pub fn new() -> Self {
        Self
    }
}

impl Default for SysMenuRepositoryAdapter {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl SysMenuRepositoryPort for SysMenuRepositoryAdapter {
    async fn find_tree_menus(&self) -> Result<Vec<SysMenuModel>, MenuError> {
        let db = db_helper::get_admin_db_connection().await?;
        Ok(SysMenu::find()
            .filter(SysMenuColumn::Constant.eq(false))
            .filter(SysMenuColumn::Status.eq(Status::Enabled))
            .all(db)
            .await?)
    }

    async fn find_all_menus(&self) -> Result<Vec<SysMenuModel>, MenuError> {
        let db = db_helper::get_admin_db_connection().await?;
        Ok(SysMenu::find().all(db).await?)
    }

    async fn find_constant_menus(&self) -> Result<Vec<SysMenuModel>, MenuError> {
        let db = db_helper::get_admin_db_connection().await?;
        Ok(SysMenu::find()
            .filter(SysMenuColumn::Constant.eq(true))
            .filter(SysMenuColumn::Status.eq(Status::Enabled))
            .all(db)
            .await?)
    }

    async fn exists_by_route_name(
        &self,
        route_name: &str,
        exclude_id: Option<i32>,
    ) -> Result<bool, MenuError> {
        let db = db_helper::get_admin_db_connection().await?;
        let exists = SysMenu::find()
            .filter(SysMenuColumn::RouteName.eq(route_name))
            .filter(SysMenuColumn::Id.ne(exclude_id.unwrap_or(-1)))
            .one(db)
            .await?
            .is_some();
        Ok(exists)
    }

    async fn find_by_id(&self, id: i32) -> Result<Option<SysMenuModel>, MenuError> {
        let db = db_helper::get_admin_db_connection().await?;
        Ok(SysMenu::find_by_id(id).one(db).await?)
    }

    async fn update(
        &self,
        id: i32,
        input: UpdateMenuInput,
        user_id: String,
    ) -> Result<SysMenuModel, MenuError> {
        let db = db_helper::get_admin_db_connection().await?;
        let mut menu: SysMenuActiveModel = SysMenu::find_by_id(id)
            .one(db)
            .await?
            .ok_or(MenuError::MenuNotFound)?
            .into();

        menu.menu_type = Set(input.menu.menu_type);
        menu.menu_name = Set(input.menu.menu_name);
        menu.icon_type = Set(input.menu.icon_type);
        menu.icon = Set(input.menu.icon);
        menu.route_name = Set(input.menu.route_name);
        menu.route_path = Set(input.menu.route_path);
        menu.component = Set(input.menu.component);
        menu.path_param = Set(input.menu.path_param);
        menu.status = Set(input.menu.status);
        menu.active_menu = Set(input.menu.active_menu);
        menu.hide_in_menu = Set(input.menu.hide_in_menu);
        menu.pid = Set(input.menu.pid);
        menu.sequence = Set(input.menu.sequence);
        menu.i18n_key = Set(input.menu.i18n_key);
        menu.keep_alive = Set(input.menu.keep_alive);
        menu.constant = Set(input.menu.constant);
        menu.href = Set(input.menu.href);
        menu.multi_tab = Set(input.menu.multi_tab);
        menu.updated_at = Set(Some(Local::now().naive_local()));
        menu.updated_by = Set(Some(user_id));

        Ok(menu.update(db).await?)
    }

    async fn find_menu_ids_by_role(
        &self,
        role_id: &str,
        domain: &str,
    ) -> Result<Vec<i32>, MenuError> {
        let db = db_helper::get_admin_db_connection().await?;
        let role_menus = SysRoleMenu::find()
            .filter(
                Condition::all()
                    .add(SysRoleMenuColumn::RoleId.eq(role_id))
                    .add(SysRoleMenuColumn::Domain.eq(domain)),
            )
            .all(db)
            .await?;

        let menu_ids: Vec<i32> = role_menus.iter().map(|rm| rm.menu_id).collect();

        if menu_ids.is_empty() {
            return Ok(vec![]);
        }

        let menus = SysMenu::find()
            .filter(
                Condition::all()
                    .add(SysMenuColumn::Id.is_in(menu_ids))
                    .add(SysMenuColumn::Status.eq(Status::Enabled))
                    .add(SysMenuColumn::Constant.eq(false)),
            )
            .all(db)
            .await?;

        Ok(menus.iter().map(|menu| menu.id).collect())
    }
}
