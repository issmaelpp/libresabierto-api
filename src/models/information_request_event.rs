use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{InformationRequest, User};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, laravel::Enum)]
#[serde(rename_all = "snake_case")]
pub enum InformationRequestEventKind {
    Submitted,
    Acknowledged,
    PartiallyAnswered,
    Answered,
    Rejected,
    NoResponse,
    DeadlineExtended,
    Appealed,
    Closed,
    Note,
}

#[model]
pub struct InformationRequestEvent {
    pub id: u64,
    pub information_request_id: u64,
    pub created_by_id: u64,
    pub kind: InformationRequestEventKind,
    pub occurred_at: Timestamp,
    pub new_due_at: Option<Timestamp>,
    pub note: Option<String>,
    pub created_at: Timestamp,

    #[belongs_to]
    pub information_request: BelongsTo<InformationRequest>,
    #[belongs_to]
    pub created_by: BelongsTo<User>,
}
