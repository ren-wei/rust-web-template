use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct AccountDeletionStatusOutput {
    /// `none` / `pending` / `deleted`
    pub status: String,
    pub requested_at: Option<i64>,
    pub effective_at: Option<i64>,
    pub cancelled_at: Option<i64>,
}

impl AccountDeletionStatusOutput {
    pub fn from_times(
        requested_at: Option<NaiveDateTime>,
        effective_at: Option<NaiveDateTime>,
        cancelled_at: Option<NaiveDateTime>,
        completed_at: Option<NaiveDateTime>,
    ) -> Self {
        let status = if completed_at.is_some() {
            "deleted"
        } else if effective_at.is_some() {
            "pending"
        } else {
            "none"
        };
        Self {
            status: status.to_string(),
            requested_at: millis(requested_at),
            effective_at: millis(effective_at),
            cancelled_at: millis(cancelled_at),
        }
    }
}

fn millis(value: Option<NaiveDateTime>) -> Option<i64> {
    value.map(|value| value.and_utc().timestamp_millis())
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AccountDeletionRunSummary {
    pub due_checked: usize,
    pub users_deleted: usize,
    pub users_incomplete: usize,
    pub users_failed: usize,
}
