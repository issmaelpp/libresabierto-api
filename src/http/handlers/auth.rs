use jsonwebtoken::{Algorithm, EncodingKey, Header, encode};
use laravel::auth::{Authenticated, Passwords, VerificationEmail};
use laravel::db;
use laravel::hash::{self, Password, PasswordHash};
use laravel::http::Created;
use laravel::mail;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::time::Timestamp;
use laravel::validation::{ValidRequest, invalid};
use serde::Serialize;
use sha1::{Digest, Sha1};
use subtle::ConstantTimeEq;

use crate::actions;
use crate::config::services::Jwt;
use crate::http::guards::{Claims, JwtGuard};
use crate::mail::ApiPasswordResetEmail;
use crate::models::{ApiToken, User, UserRole};
use crate::support::user_is_active;

static INVALID_LOGIN_HASH: tokio::sync::OnceCell<PasswordHash> = tokio::sync::OnceCell::const_new();

#[laravel::input]
#[validate(anyone)]
pub struct Register {
    #[validate(required, max_length(255))]
    name: String,
    #[transform(lowercase)]
    #[validate(required, email, unique(User::email))]
    email: String,
    #[transform(lowercase)]
    #[validate(required, min_length(3), max_length(50), unique(User::username))]
    username: String,
    #[validate(required, password, confirmed)]
    password: Password,
}

#[laravel::input]
#[validate(anyone)]
pub struct Login {
    #[transform(lowercase)]
    #[validate(required, email)]
    email: String,
    #[validate(required)]
    password: Password,
}

#[laravel::input]
#[validate(anyone)]
pub struct ForgotPassword {
    #[transform(lowercase)]
    #[validate(required, email)]
    email: String,
}

#[laravel::input]
#[validate(anyone)]
pub struct ResetPassword {
    #[validate(required)]
    token: String,
    #[transform(lowercase)]
    #[validate(required, email)]
    email: String,
    #[validate(required, password, confirmed)]
    password: Password,
}

#[derive(Serialize)]
pub struct AuthResponse {
    token: String,
    token_type: &'static str,
    expires_at: Timestamp,
    user: User,
}

pub async fn register(Valid(form): Valid<Register>) -> laravel::Result<Created<AuthResponse>> {
    let user = create!(User {
        name: &form.name,
        email: &form.email,
        username: &form.username,
        email_verified_at: None::<Timestamp>,
        role: UserRole::Citizen,
        password: &form.password,
    })
    .await?;

    send_verification_link(&user).await?;

    Ok(Created(issue_token(user).await?))
}

pub async fn login(login: ValidRequest<Login>) -> laravel::Result<Json<AuthResponse>> {
    let limit = Limit::per_minute(5);
    let key = format!("login:{}|{}", login.email.to_lowercase(), login.request().ip());

    rate_limit::check(&key, limit).await??;

    let user = User::first_where(User::email.eq(login.email.as_str())).await?;
    let matches = match user.as_ref() {
        Some(user) if hash::needs_rehash(&user.password) => {
            let dummy_hash = INVALID_LOGIN_HASH
                .get_or_try_init(|| async { hash::make("invalid login password").await })
                .await?;
            tokio::join!(
                hash::check(&login.password, &user.password),
                hash::check(&login.password, dummy_hash),
            )
            .0
        }
        Some(user) => hash::check(&login.password, &user.password).await,
        None => {
            let dummy_hash = INVALID_LOGIN_HASH
                .get_or_try_init(|| async { hash::make("invalid login password").await })
                .await?;
            hash::check(&login.password, dummy_hash).await
        }
    };

    let Some(mut user) = user.filter(|u| matches && user_is_active(u)) else {
        rate_limit::hit(&key, limit).await?;
        invalid!(email => "These credentials do not match our records.");
    };

    rate_limit::clear(&key).await?;

    if hash::needs_rehash(&user.password) {
        let password = hash::make(&login.password).await?;
        update!(user { password }).await?;
    }

    Ok(Json(issue_token(user).await?))
}

pub async fn resend_verification(Authenticated(user): Authenticated<User>) -> laravel::Result<Json<serde_json::Value>> {
    let message = if user.email_verified_at.is_some() {
        "Email is already verified."
    } else {
        send_verification_link(&user).await?;
        "Verification email sent."
    };

    Ok(Json(serde_json::json!({ "message": message })))
}

#[laravel::auth::page(verify_email)]
pub async fn verify_email(request: Request) -> laravel::Result<Json<serde_json::Value>> {
    let Some(id) = request.route("id").and_then(|id| id.parse::<u64>().ok()) else {
        laravel::abort!(403);
    };
    let Some(hash) = request.route("hash") else {
        laravel::abort!(403);
    };
    let mut user = User::find_or_fail(id).await?;
    if !user_is_active(&user) {
        laravel::abort!(403);
    }

    let expected_hash = hex::encode(Sha1::digest(user.email.as_bytes()));
    if !bool::from(hash.as_bytes().ct_eq(expected_hash.as_bytes())) {
        laravel::abort!(403);
    }

    if user.email_verified_at.is_none() {
        update!(user {
            email_verified_at: laravel::now()
        })
        .await?;
    }

    Ok(Json(serde_json::json!({ "message": "Email verified." })))
}

pub async fn forgot_password(
    passwords: Passwords<User>,
    Valid(form): Valid<ForgotPassword>,
) -> laravel::Result<Json<serde_json::Value>> {
    if let Some(user) = User::first_where(User::email.eq(form.email.as_str())).await?
        && user_is_active(&user)
    {
        passwords
            .send_reset_link_with(&form.email, async |user, token| {
                mail::to(&user)
                    .queue(ApiPasswordResetEmail {
                        name: user.name.clone(),
                        token,
                        expires_in_minutes: 60,
                    })
                    .await
            })
            .await?;
    }

    Ok(Json(serde_json::json!({
        "message": "If that email has an account, we've sent a password reset token."
    })))
}

pub async fn reset_password(
    passwords: Passwords<User>,
    Valid(form): Valid<ResetPassword>,
) -> laravel::Result<Json<serde_json::Value>> {
    let Some(existing) = User::first_where(User::email.eq(form.email.as_str())).await? else {
        invalid!(email => "This password reset token is invalid.");
    };
    if !user_is_active(&existing) {
        invalid!(email => "This password reset token is invalid.");
    }

    let user = db::transaction(async |_| {
        let user = passwords.reset(&form.email, &form.token, &form.password).await?;
        actions::accounts::revoke_all_tokens(user.id).await?;
        Ok(user)
    })
    .await?;

    let _ = user;

    Ok(Json(serde_json::json!({ "message": "Password has been reset." })))
}

pub async fn logout(
    Authenticated(user): Authenticated<User>,
    request: Request,
) -> laravel::Result<Json<serde_json::Value>> {
    let Some(token) = request.bearer_token() else {
        laravel::abort!(401);
    };
    let Some(claims) = JwtGuard::decode_token(token) else {
        laravel::abort!(401);
    };
    let (Ok(token_id), Ok(user_id)) = (claims.jti.parse::<u64>(), claims.sub.parse::<u64>()) else {
        laravel::abort!(401);
    };
    let Some(mut api_token) = ApiToken::find(token_id).await? else {
        laravel::abort!(401);
    };

    if api_token.user_id != user.id || api_token.user_id != user_id {
        laravel::abort!(401);
    }

    update!(api_token {
        revoked_at: laravel::now()
    })
    .await?;

    Ok(Json(serde_json::json!({ "message": "Logged out." })))
}

pub async fn logout_all(Authenticated(user): Authenticated<User>) -> laravel::Result<Json<serde_json::Value>> {
    actions::accounts::revoke_all_tokens(user.id).await?;

    Ok(Json(serde_json::json!({ "message": "Logged out of all sessions." })))
}

async fn issue_token(user: User) -> laravel::Result<AuthResponse> {
    let expires_at = laravel::now().plus(30.days()).timestamp();
    let api_token = create!(ApiToken {
        user_id: user.id,
        expires_at,
        revoked_at: None::<Timestamp>,
    })
    .await?;
    let claims = Claims {
        sub: user.id.to_string(),
        jti: api_token.id.to_string(),
        exp: expires_at.as_second() as usize,
    };
    let secret = laravel::config().section::<Jwt>().secret.clone();
    let encoding_key = EncodingKey::from_secret(secret.as_bytes()).map_err(|error| laravel::Error::new(500, error))?;
    let token = encode(&Header::new(Algorithm::HS256), &claims, &encoding_key)
        .map_err(|error| laravel::Error::new(500, error))?;

    Ok(AuthResponse {
        token,
        token_type: "Bearer",
        expires_at,
        user,
    })
}

pub(crate) async fn send_verification_link(user: &User) -> laravel::Result<()> {
    if user.email_verified_at.is_some() {
        return Ok(());
    }

    let hash = hex::encode(Sha1::digest(user.email.as_bytes()));
    let url = laravel::url::temporary_signed_route(verify_email, 60.minutes(), (user.id, hash))?;

    mail::to(user).queue(VerificationEmail { url }).await
}
