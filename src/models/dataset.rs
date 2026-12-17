use laravel::auth::{Access, policy};
use laravel::model::{BelongsTo, BelongsToMany, HasMany, model};
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{Category, DatasetVersion, InformationRequest, License, Organization, Tag, User, Zone};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, laravel::Enum)]
#[serde(rename_all = "snake_case")]
pub enum DatasetStatus {
    Draft,
    Published,
    Archived,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, laravel::Enum)]
#[serde(rename_all = "snake_case")]
pub enum DatasetPeriodicity {
    Unknown,
    Daily,
    Weekly,
    Monthly,
    Quarterly,
    Yearly,
    Irregular,
    Static,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, laravel::Enum)]
#[serde(rename_all = "snake_case")]
pub enum DatasetOrigin {
    OfficialPublication,
    InformationRequest,
    CommunityCollected,
    SurveyDerived,
    Derived,
    Other,
}

#[model]
pub struct Dataset {
    pub id: u64,
    pub owner_id: u64,
    pub organization_id: Option<u64>,
    pub license_id: Option<u64>,
    pub zone_id: Option<u64>,
    pub category_id: Option<u64>,
    pub information_request_id: Option<u64>,
    pub title: String,
    pub slug: String,
    pub description: Option<String>,
    pub status: DatasetStatus,
    pub periodicity: DatasetPeriodicity,
    pub origin: DatasetOrigin,
    pub source_url: Option<String>,
    pub published_at: Option<Timestamp>,
    pub hidden_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub deleted_at: Option<Timestamp>,

    #[belongs_to]
    pub owner: BelongsTo<User>,
    #[belongs_to]
    pub organization: BelongsTo<Option<Organization>>,
    #[belongs_to]
    pub license: BelongsTo<Option<License>>,
    #[belongs_to]
    pub zone: BelongsTo<Option<Zone>>,
    #[belongs_to]
    pub category: BelongsTo<Option<Category>>,
    #[belongs_to]
    pub information_request: BelongsTo<Option<InformationRequest>>,
    #[has_many]
    pub versions: HasMany<DatasetVersion>,
    #[belongs_to_many]
    pub tags: BelongsToMany<Tag>,
}

pub struct DatasetPolicy;

#[policy]
impl DatasetPolicy {
    pub fn view(user: Option<&User>, dataset: &Dataset) -> Access {
        if dataset.deleted_at.is_some() {
            return Access::deny_as_not_found();
        }
        if dataset.hidden_at.is_some() {
            return if user.is_some_and(|u| u.role.can_moderate()) {
                Access::allow()
            } else {
                Access::deny_as_not_found()
            };
        }
        if dataset.status == DatasetStatus::Published {
            return Access::allow();
        }
        if user.is_some_and(|u| u.id == dataset.owner_id || u.role.can_publish_editorial()) {
            Access::allow()
        } else {
            Access::deny_as_not_found()
        }
    }

    pub fn create(user: &User) -> Access {
        if user.role.can_author_content() {
            Access::allow()
        } else {
            Access::deny("Only collaborators, editors, or administrators may create datasets.")
        }
    }

    pub fn update(user: &User, dataset: &Dataset) -> Access {
        if dataset.deleted_at.is_some() {
            return Access::deny_as_not_found();
        }
        if dataset.hidden_at.is_some() {
            return if user.role.can_moderate() {
                Access::deny("Hidden datasets cannot be edited.")
            } else {
                Access::deny_as_not_found()
            };
        }
        if user.id == dataset.owner_id || user.role.can_publish_editorial() {
            Access::allow()
        } else if dataset.status == DatasetStatus::Published {
            Access::deny("You are not authorized to edit this dataset.")
        } else {
            Access::deny_as_not_found()
        }
    }

    pub fn publish(user: &User, dataset: &Dataset) -> Access {
        if dataset.deleted_at.is_some() {
            return Access::deny_as_not_found();
        }
        if dataset.hidden_at.is_some() {
            return if user.role.can_moderate() {
                Access::deny("Hidden datasets cannot be published.")
            } else {
                Access::deny_as_not_found()
            };
        }
        if (user.id == dataset.owner_id && user.role.can_author_content()) || user.role.can_publish_editorial() {
            Access::allow()
        } else if dataset.status == DatasetStatus::Published || user.id == dataset.owner_id {
            Access::deny("You are not authorized to publish or archive this dataset.")
        } else {
            Access::deny_as_not_found()
        }
    }

    pub fn delete(user: &User, dataset: &Dataset) -> Access {
        if dataset.deleted_at.is_some() {
            return Access::deny_as_not_found();
        }
        if dataset.hidden_at.is_some() && !user.role.is_admin() {
            return if user.role.can_moderate() {
                Access::deny("You are not authorized to delete this dataset.")
            } else {
                Access::deny_as_not_found()
            };
        }
        if user.role.is_admin() || (user.id == dataset.owner_id && dataset.status == DatasetStatus::Draft) {
            Access::allow()
        } else if dataset.status == DatasetStatus::Published
            || user.id == dataset.owner_id
            || user.role.can_publish_editorial()
        {
            Access::deny("You are not authorized to delete this dataset.")
        } else {
            Access::deny_as_not_found()
        }
    }
}
