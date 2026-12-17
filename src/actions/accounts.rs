use laravel::db;
use laravel::hash;
use laravel::model::update;
use laravel::time::Timestamp;
use sha2::{Digest, Sha256};

use crate::models::{ApiToken, User};
use crate::support::conflict;

pub async fn revoke_all_tokens(user_id: u64) -> laravel::Result<()> {
    let now = laravel::now().timestamp();

    update!(ApiToken::query().filter(ApiToken::user_id.eq(user_id) & ApiToken::revoked_at.is_null()) {
        revoked_at: Some(now),
    })
    .await?;

    Ok(())
}

pub async fn revoke_other_tokens(user_id: u64, current_token_id: u64) -> laravel::Result<()> {
    let now = laravel::now().timestamp();

    update!(
        ApiToken::query().filter(
            ApiToken::user_id.eq(user_id)
                & ApiToken::id.ne(current_token_id)
                & ApiToken::revoked_at.is_null()
        ) {
            revoked_at: Some(now),
        }
    )
    .await?;

    Ok(())
}

pub async fn anonymize_user(user_id: u64) -> laravel::Result<User> {
    let now = laravel::now().timestamp();
    let random_seed = format!("{}:{}", user_id, now.as_second());
    let random_secret = hex::encode(Sha256::digest(random_seed.as_bytes()));
    let password = hash::make(&random_secret).await?;

    db::transaction(async |_| {
        let mut user = User::query()
            .filter(User::id.eq(user_id) & User::deleted_at.is_null())
            .lock_for_update()
            .first_or_fail()
            .await?;

        if user.anonymized_at.is_some() {
            return Err(conflict("This account has already been anonymized."));
        }

        let anonymized_email = format!("anonymized+{}@anonymized.local", user.id);
        let anonymized_username = format!("anonymized_{}", user.id);
        let anonymized_name = format!("Anonymized User #{}", user.id);

        update!(user {
            name: anonymized_name,
            email: anonymized_email,
            username: anonymized_username,
            bio: None::<String>,
            zone_id: None::<u64>,
            email_verified_at: None::<Timestamp>,
            remember_token: None::<laravel::auth::RememberToken>,
            password: password,
            anonymized_at: Some(now),
        })
        .await?;

        revoke_all_tokens(user.id).await?;

        Ok(user)
    })
    .await
}
