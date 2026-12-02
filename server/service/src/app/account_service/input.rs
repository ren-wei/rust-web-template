#[derive(Debug, Clone)]
pub struct RequestAccountDeletionInput {
    pub password: String,
    pub confirm_text: String,
    pub reason: Option<String>,
    pub current_token: String,
}
