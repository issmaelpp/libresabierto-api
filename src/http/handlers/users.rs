use laravel::auth::Authenticated;
use laravel::db;
use laravel::hash::{self, Password};
use laravel::model::update;
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::validation::{Sometimes, ValidRequest, invalid};
use serde::Serialize;

use crate::actions;
use crate::http::guards::{JwtGuard, optional_user};
use crate::http::handlers::auth;
use crate::models::{User, UserPolicy, UserRole, Zone};

#[derive(Serialize)]
pub struct PublicUser {
    pub id: u64,
    pub name: String,
    pub username: String,
    pub bio: Option<String>,
    pub role: UserRole,
    pub zone_id: Option<u64>,
    pub reputation_points: i64,
    pub anonymized_at: Option<Timestamp>,
    pub created_at: Timestamp,
}

impl From<User> for PublicUser {
    fn from(user: User) -> Self {
        Self {
            id: user.id,
            name: user.name,
            username: user.username,
            bio: user.bio,
            role: user.role,
            zone_id: user.zone_id,
            reputation_points: user.reputation_points,
            anonymized_at: user.anonymized_at,
            created_at: user.created_at,
        }
    }
}

#[laravel::input(fills = User)]
#[validate(authenticated)]
pub struct UpdateProfile {
    #[validate(required, max_length(255))]
    pub name: Sometimes<String>,
    #[validate(max_length(1000))]
    pub bio: Sometimes<Option<String>>,
    pub zone_id: Sometimes<Option<u64>>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdatePassword {
    #[validate(required, current_password)]
    pub current_password: Password,
    #[validate(required, password, confirmed)]
    pub password: Password,
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateEmail {
    #[validate(required, current_password)]
    pub current_password: Password,
    #[transform(lowercase)]
    #[validate(required, email, unique(User::email, ignore = user))]
    pub email: String,
}

#[laravel::input]
#[validate(authenticated)]
pub struct AnonymizeAccount {
    #[validate(required, current_password)]
    pub current_password: Password,
    #[validate(required)]
    pub confirmation: String,
}

#[laravel::input]
#[validate(authorize(UserPolicy::update_role, route("user")))]
pub struct UpdateUserRole {
    #[validate(required)]
    pub role: UserRole,
}

pub async fn me(Authenticated(user): Authenticated<User>) -> Json<User> {
    Json(user)
}

pub async fn update_me(
    Authenticated(mut user): Authenticated<User>,
    Valid(input): Valid<UpdateProfile>,
) -> laravel::Result<Json<User>> {
    if let Sometimes::Present(Some(zone_id)) = input.zone_id {
        let active_zone = Zone::query()
            .filter(Zone::id.eq(zone_id) & Zone::deleted_at.is_null())
            .exists()
            .await?;

        if !active_zone {
            invalid!(zone_id => "The selected zone is invalid.");
        }
    }

    update!(user { ..input }).await?;

    Ok(Json(user))
}

pub async fn update_password(
    Authenticated(mut user): Authenticated<User>,
    input: ValidRequest<UpdatePassword>,
) -> laravel::Result<Json<serde_json::Value>> {
    let current_token_id = JwtGuard::current_token_id(input.request());
    let (form, _) = input.into_parts();
    let password = hash::make(&form.password).await?;

    db::transaction(async |_| {
        update!(user { password }).await?;

        match current_token_id {
            Some(token_id) => actions::accounts::revoke_other_tokens(user.id, token_id).await?,
            None => actions::accounts::revoke_all_tokens(user.id).await?,
        }

        Ok(())
    })
    .await?;

    Ok(Json(serde_json::json!({ "message": "Password updated." })))
}

pub async fn update_email(
    Authenticated(mut user): Authenticated<User>,
    input: ValidRequest<UpdateEmail>,
) -> laravel::Result<Json<serde_json::Value>> {
    if input.email == user.email {
        invalid!(email => "The new email address must be different from your current email.");
    }

    let current_token_id = JwtGuard::current_token_id(input.request());
    let (form, _) = input.into_parts();

    db::transaction(async |_| {
        update!(user {
            email: &form.email,
            email_verified_at: None::<Timestamp>,
        })
        .await?;

        match current_token_id {
            Some(token_id) => actions::accounts::revoke_other_tokens(user.id, token_id).await?,
            None => actions::accounts::revoke_all_tokens(user.id).await?,
        }

        Ok(())
    })
    .await?;

    auth::send_verification_link(&user).await?;

    Ok(Json(serde_json::json!({
        "message": "Email updated. Please verify your new email address.",
        "user": user,
    })))
}

pub async fn anonymize_me(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<AnonymizeAccount>,
) -> laravel::Result<Json<serde_json::Value>> {
    if input.confirmation != "ANONYMIZE" {
        invalid!(confirmation => "Type ANONYMIZE to confirm account anonymization.");
    }

    actions::accounts::anonymize_user(user.id).await?;

    Ok(Json(serde_json::json!({ "message": "Account anonymized." })))
}

pub async fn show(target: User, request: Request) -> laravel::Result<Json<PublicUser>> {
    let viewer = optional_user(&request).await?;
    UserPolicy::view_profile(viewer.as_ref(), &target).authorize()?;

    Ok(Json(PublicUser::from(target)))
}

pub async fn update_role(
    Authenticated(_actor): Authenticated<User>,
    mut target: User,
    Valid(input): Valid<UpdateUserRole>,
) -> laravel::Result<Json<PublicUser>> {
    update!(target { role: input.role }).await?;

    Ok(Json(PublicUser::from(target)))
}

pub async fn anonymize(
    Authenticated(actor): Authenticated<User>,
    target: User,
) -> laravel::Result<Json<serde_json::Value>> {
    actor.authorize(UserPolicy::anonymize, &target).await?;

    actions::accounts::anonymize_user(target.id).await?;

    Ok(Json(serde_json::json!({ "message": "Account anonymized." })))
}
