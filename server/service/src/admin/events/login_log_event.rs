use chrono::Local;
use sea_orm::{ActiveModelTrait, DatabaseConnection, Set};
use server_core::web::error::AppError;
use server_model::entities::sys_login_log::ActiveModel as SysLoginLogActiveModel;

pub struct LoginLogEvent {
    pub user_id: String,
    pub username: String,
    pub domain: String,
    pub ip: String,
    pub port: Option<i32>,
    pub address: String,
    pub user_agent: String,
    pub request_id: String,
    pub login_type: String,
    pub result: String,
    pub fail_reason: Option<String>,
}

impl LoginLogEvent {
    pub async fn handle(self, db: &DatabaseConnection) -> Result<(), AppError> {
        SysLoginLogActiveModel {
            user_id: Set(self.user_id.clone()),
            username: Set(self.username),
            domain: Set(self.domain),
            login_time: Set(Local::now().naive_local()),
            ip: Set(self.ip),
            port: Set(self.port),
            address: Set(self.address),
            user_agent: Set(self.user_agent),
            request_id: Set(self.request_id),
            r#type: Set(self.login_type),
            created_at: Set(Local::now().naive_local()),
            created_by: Set(self.user_id),
            result: Set(self.result),
            fail_reason: Set(self.fail_reason),
            ..Default::default()
        }
        .insert(db)
        .await
        .map_err(AppError::from)?;

        Ok(())
    }
}
