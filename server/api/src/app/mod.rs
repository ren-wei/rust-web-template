pub use account_api::{cancel_deletion, get_deletion_status, request_deletion};
pub use auth_api::{
    change_password, get_user_info, login, logout, refresh_token, register, reset_password,
    send_verification_code, update_profile,
};

mod account_api;
mod auth_api;

pub fn openapi() -> utoipa::openapi::OpenApi {
    use utoipa::OpenApi;

    let mut doc = auth_api::openapi::AuthOpenApi::openapi();
    doc.merge(account_api::openapi());
    doc
}
