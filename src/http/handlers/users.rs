use laravel::auth::Authenticated;
use laravel::prelude::*;

use crate::models::User;

pub async fn me(Authenticated(user): Authenticated<User>) -> Json<User> {
    Json(user)
}
