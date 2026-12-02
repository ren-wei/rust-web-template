//! 系统菜单服务实现
//! 使用依赖注入模式，通过端口抽象外部依赖

use async_trait::async_trait;
use server_core::web::auth::User;
use server_global::project_warn;
use server_model::entities::sys_menu::Model as SysMenuModel;
use server_utils::TreeBuilder;
use std::collections::HashMap;
use std::sync::Arc;
use tracing::instrument;

use super::errors::MenuError;
use super::input::UpdateMenuInput;
use super::output::{MenuRoute, MenuTree, RouteMeta};
use super::ports::SysMenuRepositoryPort;
use crate::admin::helper::user_directory::UserDirectoryPort;

/// 系统菜单服务 Trait
#[async_trait]
pub trait TMenuService: Send + Sync {
    /// 查询菜单树（启用的非固定菜单）
    async fn tree_menu(&self) -> Result<Vec<MenuTree>, MenuError>;

    /// 查询全部菜单列表
    async fn get_menu_list(&self) -> Result<Vec<MenuTree>, MenuError>;

    /// 查询常量路由
    async fn get_constant_routes(&self) -> Result<Vec<MenuRoute>, MenuError>;

    /// 获取菜单详情
    async fn get_menu(&self, id: i32) -> Result<SysMenuModel, MenuError>;

    /// 更新菜单
    async fn update_menu(
        &self,
        input: UpdateMenuInput,
        user: User,
    ) -> Result<SysMenuModel, MenuError>;

    /// 查询角色已分配的菜单 ID
    async fn get_menu_ids_by_role_id(
        &self,
        role_id: String,
        domain: String,
    ) -> Result<Vec<i32>, MenuError>;
}

/// 依赖注入的系统菜单服务
#[derive(Clone)]
pub struct SysMenuService {
    menu_repo: Arc<dyn SysMenuRepositoryPort>,
    user_directory: Arc<dyn UserDirectoryPort>,
}

impl SysMenuService {
    /// 创建新的系统菜单服务实例
    pub fn new(
        menu_repo: Box<dyn SysMenuRepositoryPort>,
        user_directory: Box<dyn UserDirectoryPort>,
    ) -> Self {
        Self {
            menu_repo: Arc::from(menu_repo),
            user_directory: Arc::from(user_directory),
        }
    }

    /// 将菜单实体转换为菜单树节点
    fn build_menu_tree(menu: &SysMenuModel, names: &HashMap<String, String>) -> MenuTree {
        MenuTree {
            id: menu.id,
            pid: menu.pid.clone(),
            menu_type: menu.menu_type.clone(),
            menu_name: menu.menu_name.clone(),
            icon_type: menu.icon_type,
            icon: menu.icon.clone(),
            route_name: menu.route_name.clone(),
            route_path: menu.route_path.clone(),
            component: menu.component.clone(),
            path_param: menu.path_param.clone(),
            status: menu.status.clone(),
            active_menu: menu.active_menu.clone(),
            hide_in_menu: menu.hide_in_menu,
            sequence: menu.sequence,
            i18n_key: menu.i18n_key.clone(),
            keep_alive: menu.keep_alive,
            constant: menu.constant,
            href: menu.href.clone(),
            multi_tab: menu.multi_tab,
            created_at: menu.created_at.and_utc().timestamp_millis() as u64,
            created_by: menu.created_by.clone(),
            created_by_name: names.get(&menu.created_by).cloned(),
            updated_at: menu
                .updated_at
                .map(|t| t.and_utc().timestamp_millis() as u64),
            updated_by: menu.updated_by.clone(),
            children: None,
        }
    }

    /// 菜单实体列表 → 菜单树节点，并批量回填创建人名称
    async fn build_menu_trees(&self, menus: &[SysMenuModel]) -> Result<Vec<MenuTree>, MenuError> {
        let user_ids: Vec<String> = menus.iter().map(|menu| menu.created_by.clone()).collect();
        let names = self
            .user_directory
            .find_display_names(&user_ids)
            .await
            .map_err(MenuError::from)?;

        Ok(menus
            .iter()
            .map(|menu| Self::build_menu_tree(menu, &names))
            .collect())
    }

    /// 根据父级 ID 构建菜单树形结构
    fn build_tree_structure(menu_trees: Vec<MenuTree>) -> Vec<MenuTree> {
        TreeBuilder::build(
            menu_trees,
            |node| node.id,
            |node| {
                if node.pid == "0" {
                    None
                } else {
                    Some(node.pid.parse::<i32>().unwrap_or(-1))
                }
            },
            |node| node.sequence,
            |node, children| node.children = Some(children),
        )
    }

    /// 校验菜单路由名称是否重复
    async fn check_menu_exists(
        &self,
        exclude_id: Option<i32>,
        route_name: &str,
    ) -> Result<(), MenuError> {
        if self
            .menu_repo
            .exists_by_route_name(route_name, exclude_id)
            .await?
        {
            project_warn!("Menu route name already exists: route_name={}", route_name);
            return Err(MenuError::DuplicateRouteName);
        }
        Ok(())
    }
}

#[async_trait]
impl TMenuService for SysMenuService {
    #[instrument(skip_all)]
    async fn tree_menu(&self) -> Result<Vec<MenuTree>, MenuError> {
        let menus = self.menu_repo.find_tree_menus().await?;
        let menu_trees = self.build_menu_trees(&menus).await?;
        Ok(Self::build_tree_structure(menu_trees))
    }

    #[instrument(skip_all)]
    async fn get_menu_list(&self) -> Result<Vec<MenuTree>, MenuError> {
        let menus = self.menu_repo.find_all_menus().await?;
        let menu_trees = self.build_menu_trees(&menus).await?;
        Ok(Self::build_tree_structure(menu_trees))
    }

    #[instrument(skip_all)]
    async fn get_constant_routes(&self) -> Result<Vec<MenuRoute>, MenuError> {
        let menus = self.menu_repo.find_constant_menus().await?;
        let result = menus
            .into_iter()
            .map(|menu| MenuRoute {
                id: menu.id,
                pid: menu.pid,
                name: menu.route_name,
                path: menu.route_path,
                component: menu.component,
                meta: RouteMeta {
                    title: menu.menu_name,
                    i18n_key: menu.i18n_key,
                    keep_alive: menu.keep_alive,
                    constant: menu.constant,
                    icon: menu.icon,
                    order: menu.sequence,
                    href: menu.href,
                    hide_in_menu: menu.hide_in_menu,
                    active_menu: menu.active_menu,
                    multi_tab: menu.multi_tab,
                },
                children: vec![].into(),
            })
            .collect();

        Ok(result)
    }

    #[instrument(skip_all)]
    async fn get_menu(&self, id: i32) -> Result<SysMenuModel, MenuError> {
        self.menu_repo.find_by_id(id).await?.ok_or_else(|| {
            project_warn!("Menu not found: id={}", id);
            MenuError::MenuNotFound
        })
    }

    #[instrument(skip_all)]
    async fn update_menu(
        &self,
        input: UpdateMenuInput,
        user: User,
    ) -> Result<SysMenuModel, MenuError> {
        self.menu_repo.find_by_id(input.id).await?.ok_or_else(|| {
            project_warn!("Menu not found: id={}", input.id);
            MenuError::MenuNotFound
        })?;

        self.check_menu_exists(Some(input.id), &input.menu.route_name)
            .await?;
        self.menu_repo.update(input.id, input, user.user_id()).await
    }

    #[instrument(skip_all)]
    async fn get_menu_ids_by_role_id(
        &self,
        role_id: String,
        domain: String,
    ) -> Result<Vec<i32>, MenuError> {
        role_id.parse::<i32>().map_err(|_| {
            project_warn!("Invalid role ID: role_id={}", role_id);
            MenuError::MenuNotFound
        })?;
        self.menu_repo
            .find_menu_ids_by_role(&role_id, &domain)
            .await
    }
}
