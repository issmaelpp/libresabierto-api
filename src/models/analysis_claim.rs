use laravel::auth::{Access, policy};
use laravel::model::{BelongsTo, HasMany, model};
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{Analysis, AnalysisStatus, ClaimReview, ClaimSource, User};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, laravel::Enum)]
#[serde(rename_all = "snake_case")]
pub enum AnalysisClaimKind {
    Hypothesis,
    Conclusion,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, laravel::Enum)]
#[serde(rename_all = "snake_case")]
pub enum AnalysisClaimStatus {
    Proposed,
    Confirmed,
    Disputed,
    Rejected,
}

#[model]
pub struct AnalysisClaim {
    pub id: u64,
    pub analysis_id: u64,
    pub author_id: u64,
    pub kind: AnalysisClaimKind,
    pub title: Option<String>,
    pub body: String,
    pub status: AnalysisClaimStatus,
    pub hidden_at: Option<Timestamp>,
    pub locked_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub deleted_at: Option<Timestamp>,

    #[belongs_to]
    pub analysis: BelongsTo<Analysis>,
    #[belongs_to]
    pub author: BelongsTo<User>,
    #[has_many(foreign_key = "claim_id")]
    pub sources: HasMany<ClaimSource>,
    #[has_many(foreign_key = "claim_id")]
    pub reviews: HasMany<ClaimReview>,
}

pub struct AnalysisClaimPolicy;

#[policy]
impl AnalysisClaimPolicy {
    pub fn create(user: &User, analysis: &Analysis) -> Access {
        if analysis.deleted_at.is_some() || analysis.hidden_at.is_some() {
            return Access::deny_as_not_found();
        }
        if user.id == analysis.author_id
            || user.role.can_publish_editorial()
            || (analysis.status == AnalysisStatus::Open && user.role.can_author_content())
        {
            Access::allow()
        } else {
            Access::deny("You are not authorized to add claims to this analysis.")
        }
    }

    pub fn update(user: &User, claim: &AnalysisClaim) -> Access {
        if claim.deleted_at.is_some() {
            return Access::deny_as_not_found();
        }
        if claim.hidden_at.is_some() {
            return if user.role.can_moderate() {
                Access::deny("Hidden claims cannot be edited.")
            } else {
                Access::deny_as_not_found()
            };
        }
        if user.id == claim.author_id || user.role.can_publish_editorial() {
            Access::allow()
        } else {
            Access::deny("You are not authorized to edit this claim.")
        }
    }

    pub fn review(user: &User, claim: &AnalysisClaim) -> Access {
        if claim.deleted_at.is_some() || claim.hidden_at.is_some() {
            return Access::deny_as_not_found();
        }
        if user.id == claim.author_id {
            return Access::deny("You cannot review your own claim.");
        }
        if user.role.can_author_content() || user.role.can_moderate() {
            Access::allow()
        } else {
            Access::deny("Only collaborators, editors, moderators, or administrators may review claims.")
        }
    }
}
