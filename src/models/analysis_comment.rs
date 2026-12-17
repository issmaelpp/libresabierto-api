use laravel::auth::{Access, policy};
use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::models::{Analysis, User};

#[model]
pub struct AnalysisComment {
    pub id: u64,
    pub analysis_id: u64,
    pub user_id: u64,
    pub parent_id: Option<u64>,
    pub body: String,
    pub hidden_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub deleted_at: Option<Timestamp>,

    #[belongs_to]
    pub analysis: BelongsTo<Analysis>,
    #[belongs_to]
    pub user: BelongsTo<User>,
    #[belongs_to]
    pub parent: BelongsTo<Option<AnalysisComment>>,
}

pub struct AnalysisCommentPolicy;

#[policy]
impl AnalysisCommentPolicy {
    pub fn update(user: &User, comment: &AnalysisComment) -> Access {
        if comment.deleted_at.is_some() || comment.hidden_at.is_some() {
            return Access::deny_as_not_found();
        }
        if user.id == comment.user_id {
            Access::allow()
        } else {
            Access::deny("You can only edit your own comments.")
        }
    }

    pub fn delete(user: &User, comment: &AnalysisComment) -> Access {
        if comment.deleted_at.is_some() {
            return Access::deny_as_not_found();
        }
        if user.id == comment.user_id || user.role.is_admin() {
            Access::allow()
        } else {
            Access::deny("You are not authorized to delete this comment.")
        }
    }
}
