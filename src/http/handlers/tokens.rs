use laravel::auth::Authenticated;
use laravel::http::NoContent;
use laravel::model::update;
use laravel::pagination::Paginator;
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::Serialize;

use crate::http::guards::JwtGuard;
use crate::models::{ApiToken, ApiTokenPolicy, User};

#[derive(Serialize)]
pub struct ApiTokenSummary {
    pub id: u64,
    pub expires_at: Timestamp,
    pub revoked_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub is_current: bool,
    pub is_active: bool,
}

pub async fn index(
    Authenticated(user): Authenticated<User>,
    request: Request,
) -> laravel::Result<Json<Paginator<ApiTokenSummary>>> {
    user.authorize(ApiTokenPolicy::view_any, ()).await?;

    let current_id = JwtGuard::current_token_id(&request);
    let now = laravel::now().timestamp();

    let tokens = ApiToken::query()
        .filter(ApiToken::user_id.eq(user.id))
        .order_by(ApiToken::created_at.desc())
        .order_by(ApiToken::id.desc())
        .paginate(20)
        .await?
        .map(|token| ApiTokenSummary {
            id: token.id,
            expires_at: token.expires_at,
            revoked_at: token.revoked_at,
            created_at: token.created_at,
            is_current: current_id == Some(token.id),
            is_active: token.revoked_at.is_none() && token.expires_at > now,
        });

    Ok(Json(tokens))
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    mut api_token: ApiToken,
) -> laravel::Result<NoContent> {
    user.authorize(ApiTokenPolicy::delete, &api_token).await?;

    if api_token.revoked_at.is_none() {
        update!(api_token {
            revoked_at: Some(laravel::now().timestamp()),
        })
        .await?;
    }

    Ok(NoContent)
}
