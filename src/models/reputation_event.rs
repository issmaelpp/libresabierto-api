use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::User;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, laravel::Enum)]
#[serde(rename_all = "snake_case")]
pub enum ReputationEventReason {
    ArticlePublished,
    DatasetPublished,
    AnalysisPublished,
    ClaimConfirmed,
    ReportUpheld,
    ManualAdjustment,
    Other,
}

#[model]
pub struct ReputationEvent {
    pub id: u64,
    pub user_id: u64,
    pub points: i32,
    pub reason: ReputationEventReason,
    pub reference_type: Option<String>,
    pub reference_id: Option<i64>,
    pub created_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
}
