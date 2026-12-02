use sea_orm_migration::{prelude::*, sea_orm::Statement};

#[derive(DeriveMigrationName)]
pub struct Migration;

/// 将旧版本内置菜单的英文键名同步为中文标题。
///
/// 仅匹配旧种子中的原始值，避免覆盖管理员后来手工修改过的菜单名称。
const MENU_NAMES: [(&str, &str, &str); 15] = [
    ("1", "login", "登录"),
    ("2", "403", "无权限"),
    ("3", "404", "页面不存在"),
    ("4", "500", "服务器错误"),
    ("5", "iframe-page", "内嵌页面"),
    ("50", "home", "首页"),
    ("51", "access-key", "访问密钥"),
    ("52", "log", "日志审计"),
    ("54", "manage", "系统管理"),
    ("62", "manage_menu", "菜单/路由管理"),
    ("63", "manage_role", "角色管理"),
    ("64", "manage_user", "用户管理"),
    ("65", "manage_user-detail", "用户详情"),
    ("71", "log_login", "登录日志"),
    ("72", "log_operation", "操作日志"),
];

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        let db = manager.get_connection();

        for (id, old_name, new_name) in MENU_NAMES {
            let sql = format!(
                "UPDATE sys_menu SET menu_name = '{new_name}' \
                 WHERE id = {id} AND menu_name = '{old_name}'"
            );
            db.execute(Statement::from_string(manager.get_database_backend(), sql))
                .await?;
        }

        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        let db = manager.get_connection();

        for (id, old_name, new_name) in MENU_NAMES {
            let sql = format!(
                "UPDATE sys_menu SET menu_name = '{old_name}' \
                 WHERE id = {id} AND menu_name = '{new_name}'"
            );
            db.execute(Statement::from_string(manager.get_database_backend(), sql))
                .await?;
        }

        Ok(())
    }
}
