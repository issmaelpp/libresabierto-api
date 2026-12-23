use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{AnalysisClaim, Source};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, laravel::Enum)]
#[serde(rename_all = "snake_case")]
pub enum ClaimSourceStance {
    Supports,
    Contradicts,
    Context,
}

#[model(table = "claim_source")]
pub struct ClaimSource {
    pub id: u64,
    pub claim_id: u64,
    pub source_id: u64,
    pub stance: ClaimSourceStance,
    pub excerpt: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub claim: BelongsTo<AnalysisClaim>,
    #[belongs_to]
    pub source: BelongsTo<Source>,
}
