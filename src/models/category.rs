use laravel::auth::{Access, policy};
use laravel::model::{HasMany, model};
use laravel::time::Timestamp;

use crate::models::{Article, User};

#[model]
pub struct Category {
    pub id: u64,
    pub name: String,
    pub slug: String,
    pub description: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub deleted_at: Option<Timestamp>,

    #[has_many]
    pub articles: HasMany<Article>,
}

pub struct CategoryPolicy;

#[policy]
impl CategoryPolicy {
    pub fn manage(user: &User) -> Access {
        if user.role.is_admin() {
            Access::allow()
        } else {
            Access::deny("Only administrators may manage categories.")
        }
    }
}
