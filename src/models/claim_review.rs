use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{AnalysisClaim, User};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, laravel::Enum)]
#[serde(rename_all = "snake_case")]
pub enum ClaimReviewVerdict {
    Agree,
    Disagree,
    NeedsEvidence,
}

#[model]
pub struct ClaimReview {
    pub id: u64,
    pub claim_id: u64,
    pub user_id: u64,
    pub verdict: ClaimReviewVerdict,
    pub comment: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub claim: BelongsTo<AnalysisClaim>,
    #[belongs_to]
    pub user: BelongsTo<User>,
}
