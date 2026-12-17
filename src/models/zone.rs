use laravel::auth::{Access, policy};
use laravel::model::{BelongsTo, HasMany, model};
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{Analysis, Dataset, Survey, User};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, laravel::Enum)]
#[serde(rename_all = "snake_case")]
pub enum ZoneKind {
    City,
    Neighborhood,
    RuralArea,
    Other,
}

#[model]
pub struct Zone {
    pub id: u64,
    pub name: String,
    pub slug: String,
    pub kind: ZoneKind,
    pub parent_id: Option<u64>,
    pub description: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub deleted_at: Option<Timestamp>,

    #[has_many]
    pub users: HasMany<User>,
    #[belongs_to]
    pub parent: BelongsTo<Option<Zone>>,
    #[has_many(foreign_key = "parent_id")]
    pub children: HasMany<Zone>,
    #[has_many]
    pub datasets: HasMany<Dataset>,
    #[has_many]
    pub surveys: HasMany<Survey>,
    #[has_many]
    pub analyses: HasMany<Analysis>,
}

pub struct ZonePolicy;

#[policy]
impl ZonePolicy {
    pub fn manage(user: &User) -> Access {
        if user.role.is_admin() {
            Access::allow()
        } else {
            Access::deny("Only administrators may manage zones.")
        }
    }
}
