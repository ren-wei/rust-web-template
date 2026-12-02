mod adapters;
mod errors;
pub mod input;
pub mod output;
mod ports;
mod service;

pub use adapters::{
    RedisAccountTokenAdapter, SeaOrmAccountDeletionRepositoryAdapter, SecureAccountPasswordAdapter,
};
pub use errors::AppAccountError;
pub use input::RequestAccountDeletionInput;
pub use output::{AccountDeletionRunSummary, AccountDeletionStatusOutput};
pub use ports::{
    AccountDeletionRepositoryPort, AccountPasswordPort, AccountTokenPort, AccountUserRecord,
};
pub use service::{AppAccountDeletionService, TAppAccountDeletionService};

pub fn create_default_account_deletion_service() -> AppAccountDeletionService {
    AppAccountDeletionService::new(
        Box::new(SeaOrmAccountDeletionRepositoryAdapter::new()),
        Box::new(SecureAccountPasswordAdapter::new()),
        Box::new(RedisAccountTokenAdapter::new()),
    )
}
