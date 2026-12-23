use laravel::auth::{Access, policy};
use laravel::model::{BelongsTo, HasMany, model};
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{InformationRequestDocument, InformationRequestEvent, Organization, User};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, laravel::Enum)]
#[serde(rename_all = "snake_case")]
pub enum InformationRequestStatus {
    Draft,
    Submitted,
    Acknowledged,
    PartiallyAnswered,
    Answered,
    Rejected,
    NoResponse,
    Appealed,
    Closed,
}

#[model]
pub struct InformationRequest {
    pub id: u64,
    pub requester_id: u64,
    pub organization_id: u64,
    pub reference_code: Option<String>,
    pub subject: String,
    pub request_body: String,
    pub legal_basis: Option<String>,
    // Cached projection of the append-only event timeline.
    pub status: InformationRequestStatus,
    pub submitted_at: Option<Timestamp>,
    pub due_at: Option<Timestamp>,
    pub answered_at: Option<Timestamp>,
    pub appealed_at: Option<Timestamp>,
    pub public_url: Option<String>,
    pub hidden_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub deleted_at: Option<Timestamp>,

    #[belongs_to]
    pub requester: BelongsTo<User>,
    #[belongs_to]
    pub organization: BelongsTo<Organization>,
    #[has_many]
    pub documents: HasMany<InformationRequestDocument>,
    #[has_many]
    pub events: HasMany<InformationRequestEvent>,
}

pub struct InformationRequestPolicy;

#[policy]
impl InformationRequestPolicy {
    pub fn view_any(_user: &User) -> bool {
        true
    }

    pub fn create(_user: &User) -> bool {
        true
    }

    pub fn view(user: &User, information_request: &InformationRequest) -> Access {
        if information_request.deleted_at.is_some() {
            return Access::deny_as_not_found();
        }
        if information_request.hidden_at.is_some() && !user.role.can_moderate() {
            return Access::deny_as_not_found();
        }
        if user.id == information_request.requester_id || user.role.can_moderate() {
            Access::allow()
        } else {
            Access::deny_as_not_found()
        }
    }

    pub fn update(user: &User, information_request: &InformationRequest) -> Access {
        Self::owner_visible_access(user, information_request)
    }

    pub fn delete(user: &User, information_request: &InformationRequest) -> Access {
        Self::owner_visible_access(user, information_request)
    }

    pub fn register_event(user: &User, information_request: &InformationRequest) -> Access {
        Self::owner_visible_access(user, information_request)
    }

    pub fn register_document(user: &User, information_request: &InformationRequest) -> Access {
        Self::owner_visible_access(user, information_request)
    }

    pub fn publish(user: &User, information_request: &InformationRequest) -> Access {
        Self::owner_visible_access(user, information_request)
    }
}

impl InformationRequestPolicy {
    fn owner_visible_access(user: &User, information_request: &InformationRequest) -> Access {
        if information_request.deleted_at.is_some()
            || information_request.hidden_at.is_some()
            || user.id != information_request.requester_id
        {
            Access::deny_as_not_found()
        } else {
            Access::allow()
        }
    }
}
