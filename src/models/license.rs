use laravel::auth::{Access, policy};
use laravel::model::{Faker, HasMany, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::{Dataset, User};

#[model]
pub struct License {
    pub id: u64,
    pub name: String,
    pub spdx_id: Option<String>,
    pub url: Option<String>,
    pub allows_commercial_use: bool,
    pub allows_modifications: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many]
    pub datasets: HasMany<Dataset>,
}

pub struct LicensePolicy;

#[policy]
impl LicensePolicy {
    pub fn manage(user: &User) -> Access {
        if user.role.is_admin() {
            Access::allow()
        } else {
            Access::deny("Only administrators may manage licenses.")
        }
    }
}

#[factory(License)]
pub struct LicenseFactory;

impl LicenseFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<License> {
        create!(License {
            name: fake.words(3),
            spdx_id: Some(fake.unique().alphanumeric(8).to_uppercase()),
            url: Some(fake.url()),
            allows_commercial_use: true,
            allows_modifications: true,
        })
    }
}
