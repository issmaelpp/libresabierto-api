use laravel::auth::Authenticated;
use laravel::db;
use laravel::model::update;
use laravel::prelude::*;
use laravel::str;

use crate::models::{InformationRequest, InformationRequestPolicy, InformationRequestStatus, User};
use crate::support::conflict;

pub async fn store(
    Authenticated(user): Authenticated<User>,
    information_request: InformationRequest,
) -> laravel::Result<Json<InformationRequest>> {
    let updated = db::transaction(async |_| {
        let mut current_request = InformationRequest::query()
            .filter(InformationRequest::id.eq(information_request.id) & InformationRequest::deleted_at.is_null())
            .lock_for_update()
            .first_or_fail()
            .await?;

        user.authorize(InformationRequestPolicy::publish, &current_request)
            .await?;

        if current_request.status == InformationRequestStatus::Draft {
            return Err(conflict("Draft information requests cannot be made public."));
        }
        if current_request.public_url.is_some() {
            return Err(conflict("This information request is already public."));
        }

        let public_url = generate_public_url().await?;
        update!(current_request {
            public_url: Some(public_url)
        })
        .await?;

        Ok(current_request)
    })
    .await?;

    Ok(Json(updated))
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    information_request: InformationRequest,
) -> laravel::Result<Json<InformationRequest>> {
    let updated = db::transaction(async |_| {
        let mut current_request = InformationRequest::query()
            .filter(InformationRequest::id.eq(information_request.id) & InformationRequest::deleted_at.is_null())
            .lock_for_update()
            .first_or_fail()
            .await?;

        user.authorize(InformationRequestPolicy::publish, &current_request)
            .await?;

        if current_request.public_url.is_none() {
            return Err(conflict("This information request is not public."));
        }

        update!(current_request {
            public_url: None::<String>,
        })
        .await?;

        Ok(current_request)
    })
    .await?;

    Ok(Json(updated))
}

async fn generate_public_url() -> laravel::Result<String> {
    loop {
        let candidate = str::random(40);
        let exists = InformationRequest::query()
            .filter(InformationRequest::public_url.eq(candidate.as_str()))
            .exists()
            .await?;
        if !exists {
            return Ok(candidate);
        }
    }
}
