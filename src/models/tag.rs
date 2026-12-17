use laravel::auth::{Access, policy};
use laravel::model::{BelongsToMany, model};
use laravel::time::Timestamp;

use crate::models::{Article, Dataset, User};

#[model]
pub struct Tag {
    pub id: u64,
    pub name: String,
    pub slug: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to_many]
    pub articles: BelongsToMany<Article>,
    #[belongs_to_many]
    pub datasets: BelongsToMany<Dataset>,
}

pub struct TagPolicy;

#[policy]
impl TagPolicy {
    pub fn create(user: &User) -> Access {
        if user.role.can_author_content() {
            Access::allow()
        } else {
            Access::deny("Only collaborators, editors, or administrators may create tags.")
        }
    }

    pub fn update(user: &User) -> Access {
        if user.role.is_admin() {
            Access::allow()
        } else {
            Access::deny("Only administrators may update tags.")
        }
    }

    pub fn delete(user: &User) -> Access {
        if user.role.is_admin() {
            Access::allow()
        } else {
            Access::deny("Only administrators may delete tags.")
        }
    }
}
