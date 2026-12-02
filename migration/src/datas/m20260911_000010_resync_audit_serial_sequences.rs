use sea_orm_migration::{prelude::*, sea_orm::Statement};

#[derive(DeriveMigrationName)]
pub struct Migration;

/// 初始数据迁移使用显式 id 写入（未推进序列），业务代码此前也显式写 id，
/// 导致这些表插入新行时会主键冲突。这里把序列对齐到当前最大 id。
const TABLES: [&str; 5] = [
    "sys_user",
    "sys_role",
    "sys_domain",
    "sys_login_log",
    "sys_tokens",
];

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        let db = manager.get_connection();

        for table in TABLES {
            let sql = format!(
                "SELECT setval(pg_get_serial_sequence('{table}', 'id'), \
                 COALESCE((SELECT MAX(id) FROM {table}), 0) + 1, false)"
            );
            db.execute(Statement::from_string(manager.get_database_backend(), sql))
                .await?;
        }

        Ok(())
    }

    async fn down(&self, _manager: &SchemaManager) -> Result<(), DbErr> {
        // 序列对齐不可回滚，保持原样
        Ok(())
    }
}
