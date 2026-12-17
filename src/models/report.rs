use laravel::auth::{Access, policy};
use laravel::model::{BelongsTo, HasMany, model};
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{ModerationAction, User};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, laravel::Enum)]
#[serde(rename_all = "snake_case")]
pub enum ReportReason {
    Spam,
    Misinformation,
    Harassment,
    Privacy,
    Copyright,
    OffTopic,
    Other,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, laravel::Enum)]
#[serde(rename_all = "snake_case")]
pub enum ReportStatus {
    Pending,
    Reviewing,
    Resolved,
    Dismissed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, laravel::Enum)]
#[serde(rename_all = "snake_case")]
pub enum ReportTargetType {
    Article,
    ArticleComment,
    Analysis,
    AnalysisComment,
    AnalysisClaim,
    Dataset,
    Survey,
    InformationRequest,
    User,
}

#[model]
pub struct Report {
    pub id: u64,
    pub reporter_id: u64,
    pub resolved_by_id: Option<u64>,
    pub target_type: ReportTargetType,
    pub target_id: u64,
    pub reason: ReportReason,
    pub details: Option<String>,
    pub status: ReportStatus,
    pub resolved_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub reporter: BelongsTo<User>,
    #[belongs_to]
    pub resolved_by: BelongsTo<Option<User>>,
    #[has_many]
    pub moderation_actions: HasMany<ModerationAction>,
}

pub struct ReportPolicy;

#[policy]
impl ReportPolicy {
    pub fn view_any(user: &User) -> Access {
        if user.role.can_moderate() {
            Access::allow()
        } else {
            Access::deny("Only moderators or administrators may view all reports.")
        }
    }

    pub fn create(_user: &User) -> bool {
        true
    }

    pub fn view(user: &User, report: &Report) -> Access {
        if user.id == report.reporter_id || user.role.can_moderate() {
            Access::allow()
        } else {
            Access::deny_as_not_found()
        }
    }
}
