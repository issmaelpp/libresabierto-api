use laravel::auth::{Access, policy};
use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{Report, User};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, laravel::Enum)]
#[serde(rename_all = "snake_case")]
pub enum ModerationActionType {
    Warn,
    Hide,
    Restore,
    SuspendUser,
    UnsuspendUser,
    DismissReport,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, laravel::Enum)]
#[serde(rename_all = "snake_case")]
pub enum ModerationTargetType {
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
pub struct ModerationAction {
    pub id: u64,
    pub moderator_id: u64,
    pub report_id: Option<u64>,
    pub target_type: ModerationTargetType,
    pub target_id: u64,
    pub action_type: ModerationActionType,
    pub reason: Option<String>,
    pub created_at: Timestamp,

    #[belongs_to]
    pub moderator: BelongsTo<User>,
    #[belongs_to]
    pub report: BelongsTo<Option<Report>>,
}

pub struct ModerationActionPolicy;

#[policy]
impl ModerationActionPolicy {
    pub fn view_any(user: &User) -> Access {
        if user.role.can_moderate() {
            Access::allow()
        } else {
            Access::deny("Only moderators or administrators may view moderation actions.")
        }
    }

    pub fn create(user: &User) -> Access {
        if user.role.can_moderate() {
            Access::allow()
        } else {
            Access::deny("Only moderators or administrators may perform moderation actions.")
        }
    }
}
