use laravel::auth::{Access, policy};
use laravel::model::model;
use laravel::time::Timestamp;

use crate::models::User;

#[model]
pub struct ApiToken {
    pub id: u64,
    pub user_id: u64,
    pub expires_at: Timestamp,
    pub revoked_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

pub struct ApiTokenPolicy;

#[policy]
impl ApiTokenPolicy {
    pub fn view_any(_user: &User) -> bool {
        true
    }

    pub fn delete(user: &User, api_token: &ApiToken) -> Access {
        if user.id == api_token.user_id {
            Access::allow()
        } else {
            Access::deny_as_not_found()
        }
    }
}
