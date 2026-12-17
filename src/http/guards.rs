use jsonwebtoken::{Algorithm, DecodingKey, Validation, decode};
use laravel::auth::{Auth, RequestGuard};
use laravel::container::singleton;
use laravel::http::{Next, middleware};
use laravel::prelude::*;
use serde::{Deserialize, Serialize};

use crate::config::services::Jwt;
use crate::models::{ApiToken, User};
use crate::support::user_is_active;

#[derive(Deserialize, Serialize)]
pub(crate) struct Claims {
    pub sub: String,
    pub jti: String,
    pub exp: usize,
}

#[singleton]
pub struct JwtGuard;

impl JwtGuard {
    pub(crate) fn decode_token(token: &str) -> Option<Claims> {
        let secret = laravel::config().section::<Jwt>().secret.clone();
        let decoding_key = DecodingKey::from_secret(secret.as_bytes()).ok()?;
        let decoded = decode::<Claims>(token, &decoding_key, &Validation::new(Algorithm::HS256)).ok()?;

        Some(decoded.claims)
    }

    pub(crate) fn current_token_id(request: &Request) -> Option<u64> {
        let token = request.bearer_token()?;
        let claims = Self::decode_token(token)?;

        claims.jti.parse::<u64>().ok()
    }
}

impl RequestGuard for JwtGuard {
    type User = User;

    async fn user(&self, request: &Request) -> laravel::Result<Option<User>> {
        let Some(token) = request.bearer_token() else {
            return Ok(None);
        };

        let Some(claims) = Self::decode_token(token) else {
            return Ok(None);
        };
        let (Ok(user_id), Ok(token_id)) = (claims.sub.parse::<u64>(), claims.jti.parse::<u64>()) else {
            return Ok(None);
        };
        let Some(api_token) = ApiToken::find(token_id).await? else {
            return Ok(None);
        };
        if api_token.user_id != user_id
            || api_token.revoked_at.is_some()
            || api_token.expires_at <= laravel::now().timestamp()
        {
            return Ok(None);
        }

        let Some(user) = User::find(user_id).await? else {
            return Ok(None);
        };

        Ok(user_is_active(&user).then_some(user))
    }
}

pub async fn optional_user(request: &Request) -> laravel::Result<Option<User>> {
    RequestGuard::user(&JwtGuard, request).await
}

#[middleware]
pub async fn ensure_active_account(auth: Auth<User>, request: Request, next: Next) -> laravel::Result<Response> {
    if let Some(user) = auth.user().await?
        && !user_is_active(&user)
    {
        laravel::abort!(401, "Unauthenticated.");
    }

    Ok(next.run(request).await)
}
