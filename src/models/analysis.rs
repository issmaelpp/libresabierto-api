use laravel::auth::{Access, policy};
use laravel::model::{BelongsTo, HasMany, model};
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{
    AnalysisClaim, AnalysisComment, AnalysisDatasetVersion, AnalysisSurvey, AnalysisVisualization, User, Zone,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, laravel::Enum)]
#[serde(rename_all = "snake_case")]
pub enum AnalysisStatus {
    Draft,
    Open,
    Published,
    Archived,
}

#[model]
pub struct Analysis {
    pub id: u64,
    pub author_id: u64,
    pub zone_id: Option<u64>,
    pub title: String,
    pub slug: String,
    pub summary: Option<String>,
    pub body: Option<String>,
    pub status: AnalysisStatus,
    pub published_at: Option<Timestamp>,
    pub hidden_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub deleted_at: Option<Timestamp>,

    #[belongs_to]
    pub author: BelongsTo<User>,
    #[belongs_to]
    pub zone: BelongsTo<Option<Zone>>,
    #[has_many]
    pub claims: HasMany<AnalysisClaim>,
    #[has_many]
    pub visualizations: HasMany<AnalysisVisualization>,
    #[has_many]
    pub comments: HasMany<AnalysisComment>,
    #[has_many]
    pub dataset_versions: HasMany<AnalysisDatasetVersion>,
    #[has_many]
    pub surveys: HasMany<AnalysisSurvey>,
}

pub struct AnalysisPolicy;

#[policy]
impl AnalysisPolicy {
    pub fn view(user: Option<&User>, analysis: &Analysis) -> Access {
        if analysis.deleted_at.is_some() {
            return Access::deny_as_not_found();
        }
        if analysis.hidden_at.is_some() {
            return if user.is_some_and(|u| u.role.can_moderate()) {
                Access::allow()
            } else {
                Access::deny_as_not_found()
            };
        }
        if matches!(analysis.status, AnalysisStatus::Open | AnalysisStatus::Published) {
            return Access::allow();
        }
        if user.is_some_and(|u| u.id == analysis.author_id || u.role.can_publish_editorial()) {
            Access::allow()
        } else {
            Access::deny_as_not_found()
        }
    }

    pub fn create(user: &User) -> Access {
        if user.role.can_author_content() {
            Access::allow()
        } else {
            Access::deny("Only collaborators, editors, or administrators may create analyses.")
        }
    }

    pub fn update(user: &User, analysis: &Analysis) -> Access {
        if analysis.deleted_at.is_some() {
            return Access::deny_as_not_found();
        }
        if analysis.hidden_at.is_some() {
            return if user.role.can_moderate() {
                Access::deny("Hidden analyses cannot be edited.")
            } else {
                Access::deny_as_not_found()
            };
        }
        if user.id == analysis.author_id || user.role.can_publish_editorial() {
            Access::allow()
        } else if matches!(analysis.status, AnalysisStatus::Open | AnalysisStatus::Published) {
            Access::deny("You are not authorized to edit this analysis.")
        } else {
            Access::deny_as_not_found()
        }
    }

    pub fn publish(user: &User, analysis: &Analysis) -> Access {
        Self::update(user, analysis)
    }

    pub fn delete(user: &User, analysis: &Analysis) -> Access {
        if analysis.deleted_at.is_some() {
            return Access::deny_as_not_found();
        }
        if analysis.hidden_at.is_some() && !user.role.is_admin() {
            return if user.role.can_moderate() {
                Access::deny("You are not authorized to delete this analysis.")
            } else {
                Access::deny_as_not_found()
            };
        }
        if user.role.is_admin() || (user.id == analysis.author_id && analysis.status == AnalysisStatus::Draft) {
            Access::allow()
        } else if matches!(analysis.status, AnalysisStatus::Open | AnalysisStatus::Published)
            || user.id == analysis.author_id
            || user.role.can_publish_editorial()
        {
            Access::deny("You are not authorized to delete this analysis.")
        } else {
            Access::deny_as_not_found()
        }
    }

    pub fn comment(_user: &User, analysis: &Analysis) -> Access {
        if analysis.deleted_at.is_some()
            || analysis.hidden_at.is_some()
            || !matches!(analysis.status, AnalysisStatus::Open | AnalysisStatus::Published)
        {
            Access::deny_as_not_found()
        } else {
            Access::allow()
        }
    }
}
