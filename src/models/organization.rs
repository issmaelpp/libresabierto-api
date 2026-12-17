use laravel::auth::{Access, policy};
use laravel::model::{BelongsTo, Faker, HasMany, IntoCreate, create, factory, model};
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{Dataset, InformationRequest, User};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, laravel::Enum)]
#[serde(rename_all = "snake_case")]
pub enum OrganizationKind {
    State,
    Municipality,
    University,
    Ngo,
    International,
    Community,
    Other,
}

#[model]
pub struct Organization {
    pub id: u64,
    pub name: String,
    pub slug: String,
    pub kind: OrganizationKind,
    pub parent_id: Option<u64>,
    pub website: Option<String>,
    pub description: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub deleted_at: Option<Timestamp>,

    #[has_many]
    pub datasets: HasMany<Dataset>,
    #[has_many(foreign_key = "parent_id")]
    pub children: HasMany<Organization>,
    #[has_many]
    pub information_requests: HasMany<InformationRequest>,
    #[belongs_to]
    pub parent: BelongsTo<Option<Organization>>,
}

pub struct OrganizationPolicy;

#[policy]
impl OrganizationPolicy {
    pub fn manage(user: &User) -> Access {
        if user.role.is_admin() {
            Access::allow()
        } else {
            Access::deny("Only administrators may manage organizations.")
        }
    }
}

#[factory(Organization)]
pub struct OrganizationFactory;

impl OrganizationFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Organization> {
        create!(Organization {
            name: fake.company(),
            slug: fake.unique().slug(),
            kind: OrganizationKind::Other,
            parent_id: None::<u64>,
            website: Some(fake.url()),
            description: Some(fake.sentence()),
        })
    }
}
