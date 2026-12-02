//! 系统菜单服务端口定义
//! 使用端口-适配器模式进行依赖隔离

use async_trait::async_trait;
use server_model::entities::sys_menu::Model as SysMenuModel;

use super::errors::MenuError;
use super::input::UpdateMenuInput;

/// 系统菜单仓库端口
#[cfg_attr(test, mockall::automock)]
#[async_trait]
pub trait SysMenuRepositoryPort: Send + Sync {
    /// 查询启用的非固定菜单（用于菜单树）
    async fn find_tree_menus(&self) -> Result<Vec<SysMenuModel>, MenuError>;

    /// 查询全部菜单
    async fn find_all_menus(&self) -> Result<Vec<SysMenuModel>, MenuError>;

    /// 查询启用的固定菜单（常量路由）
    async fn find_constant_menus(&self) -> Result<Vec<SysMenuModel>, MenuError>;

    /// 判断路由名称是否已存在（可排除指定菜单 ID）
    async fn exists_by_route_name(
        &self,
        route_name: &str,
        exclude_id: Option<i32>,
    ) -> Result<bool, MenuError>;

    /// 根据 ID 查询菜单
    async fn find_by_id(&self, id: i32) -> Result<Option<SysMenuModel>, MenuError>;

    /// 更新菜单
    async fn update(
        &self,
        id: i32,
        input: UpdateMenuInput,
        user_id: String,
    ) -> Result<SysMenuModel, MenuError>;

    /// 查询角色已分配的启用的非固定菜单 ID
    async fn find_menu_ids_by_role(
        &self,
        role_id: &str,
        domain: &str,
    ) -> Result<Vec<i32>, MenuError>;
}
