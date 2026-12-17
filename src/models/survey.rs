use laravel::auth::{Access, policy};
use laravel::model::{BelongsTo, HasMany, model};
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{SurveyQuestion, SurveySubmission, User, Zone};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, laravel::Enum)]
#[serde(rename_all = "snake_case")]
pub enum SurveyStatus {
    Draft,
    Open,
    Closed,
    Archived,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, laravel::Enum)]
#[serde(rename_all = "snake_case")]
pub enum SurveyResultsVisibility {
    Public,
    AfterClose,
    Private,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, laravel::Enum)]
#[serde(rename_all = "snake_case")]
pub enum SurveyResponseMode {
    Anonymous,
    Identified,
}

#[model]
pub struct Survey {
    pub id: u64,
    pub creator_id: u64,
    pub zone_id: Option<u64>,
    pub title: String,
    pub slug: String,
    pub description: Option<String>,
    pub status: SurveyStatus,
    pub response_mode: SurveyResponseMode,
    pub results_visibility: SurveyResultsVisibility,
    pub starts_at: Option<Timestamp>,
    pub ends_at: Option<Timestamp>,
    pub hidden_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub deleted_at: Option<Timestamp>,

    #[belongs_to]
    pub creator: BelongsTo<User>,
    #[belongs_to]
    pub zone: BelongsTo<Option<Zone>>,
    #[has_many]
    pub questions: HasMany<SurveyQuestion>,
    #[has_many]
    pub submissions: HasMany<SurveySubmission>,
}

pub struct SurveyPolicy;

#[policy]
impl SurveyPolicy {
    pub fn view(user: Option<&User>, survey: &Survey) -> Access {
        if survey.deleted_at.is_some() {
            return Access::deny_as_not_found();
        }
        if survey.hidden_at.is_some() {
            return if user.is_some_and(|u| u.role.can_moderate()) {
                Access::allow()
            } else {
                Access::deny_as_not_found()
            };
        }
        if matches!(survey.status, SurveyStatus::Open | SurveyStatus::Closed) {
            return Access::allow();
        }
        if user.is_some_and(|u| u.id == survey.creator_id || u.role.can_publish_editorial()) {
            Access::allow()
        } else {
            Access::deny_as_not_found()
        }
    }

    pub fn create(user: &User) -> Access {
        if user.role.can_author_content() {
            Access::allow()
        } else {
            Access::deny("Only collaborators, editors, or administrators may create surveys.")
        }
    }

    pub fn update(user: &User, survey: &Survey) -> Access {
        if survey.deleted_at.is_some() {
            return Access::deny_as_not_found();
        }
        if survey.hidden_at.is_some() {
            return if user.role.can_moderate() {
                Access::deny("Hidden surveys cannot be edited.")
            } else {
                Access::deny_as_not_found()
            };
        }
        if user.id == survey.creator_id || user.role.can_publish_editorial() {
            Access::allow()
        } else if matches!(survey.status, SurveyStatus::Open | SurveyStatus::Closed) {
            Access::deny("You are not authorized to edit this survey.")
        } else {
            Access::deny_as_not_found()
        }
    }

    pub fn publish(user: &User, survey: &Survey) -> Access {
        Self::update(user, survey)
    }

    pub fn delete(user: &User, survey: &Survey) -> Access {
        if survey.deleted_at.is_some() {
            return Access::deny_as_not_found();
        }
        if survey.hidden_at.is_some() && !user.role.is_admin() {
            return if user.role.can_moderate() {
                Access::deny("You are not authorized to delete this survey.")
            } else {
                Access::deny_as_not_found()
            };
        }
        if user.role.is_admin() || (user.id == survey.creator_id && survey.status == SurveyStatus::Draft) {
            Access::allow()
        } else if matches!(survey.status, SurveyStatus::Open | SurveyStatus::Closed)
            || user.id == survey.creator_id
            || user.role.can_publish_editorial()
        {
            Access::deny("You are not authorized to delete this survey.")
        } else {
            Access::deny_as_not_found()
        }
    }

    pub fn participate(user: &User, survey: &Survey) -> Access {
        if survey.deleted_at.is_some() || survey.hidden_at.is_some() {
            return Access::deny_as_not_found();
        }
        if user.email_verified_at.is_none() {
            return Access::deny("A verified email address is required to participate in surveys.");
        }
        if survey.status != SurveyStatus::Open {
            return Access::deny("This survey is not open for responses.");
        }

        let now = laravel::now().timestamp();
        if survey.starts_at.is_some_and(|start| now < start) || survey.ends_at.is_some_and(|end| now > end) {
            return Access::deny("This survey is outside its active response window.");
        }

        Access::allow()
    }

    pub fn view_results(user: Option<&User>, survey: &Survey) -> Access {
        if survey.deleted_at.is_some() {
            return Access::deny_as_not_found();
        }
        if survey.hidden_at.is_some() {
            return if user.is_some_and(|u| u.role.can_moderate()) {
                Access::allow()
            } else {
                Access::deny_as_not_found()
            };
        }
        if user.is_some_and(|u| u.id == survey.creator_id || u.role.can_publish_editorial()) {
            return Access::allow();
        }
        if !matches!(survey.status, SurveyStatus::Open | SurveyStatus::Closed) {
            return Access::deny_as_not_found();
        }

        match survey.results_visibility {
            SurveyResultsVisibility::Public => Access::allow(),
            SurveyResultsVisibility::AfterClose if survey.status == SurveyStatus::Closed => Access::allow(),
            SurveyResultsVisibility::AfterClose | SurveyResultsVisibility::Private => {
                Access::deny("Survey results are not public.")
            }
        }
    }
}
