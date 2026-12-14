use jsonwebtoken::{Algorithm, DecodingKey, Validation, decode};
use laravel::auth::RequestGuard;
use laravel::container::singleton;
use laravel::prelude::*;
use serde::Deserialize;

use crate::config::services::Jwt;
use crate::models::User;

#[derive(Deserialize)]
struct Claims {
    sub: String,
}

#[singleton]
pub struct JwtGuard;

impl RequestGuard for JwtGuard {
    type User = User;

    async fn user(&self, request: &Request) -> laravel::Result<Option<User>> {
        let Some(token) = request.bearer_token() else {
            return Ok(None);
        };

        let secret = laravel::config().section::<Jwt>().secret.clone();
        let Ok(decoding_key) = DecodingKey::from_secret(secret.as_bytes()) else {
            return Ok(None);
        };
        let decoded = decode::<Claims>(token, &decoding_key, &Validation::new(Algorithm::HS256));
        let Ok(decoded) = decoded else {
            return Ok(None);
        };
        let Ok(user_id) = decoded.claims.sub.parse::<u64>() else {
            return Ok(None);
        };

        User::find(user_id).await
    }
}
