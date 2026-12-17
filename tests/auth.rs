use app::mail::ApiPasswordResetEmail;
use app::models::{User, UserRole};
use laravel::auth::VerificationEmail;
use laravel::mail;
use laravel::model::update;
use laravel::testing::prelude::*;

async fn login_token(app: &Application, user: &User, password: &str) -> laravel::Result<String> {
    let response = app
        .post("/api/v1/login")
        .json(json!({ "email": user.email, "password": password }))
        .await;
    response.assert_ok();

    Ok(response.json()["token"]
        .as_str()
        .expect("login response includes a bearer token")
        .to_owned())
}

#[laravel::test]
async fn users_can_register_and_verify_their_email(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();

    let response = app
        .post("/api/v1/register")
        .json(json!({
            "name": "Taylor",
            "email": "Taylor@example.com",
            "username": "Taylor",
            "password": "password123",
            "password_confirmation": "password123",
        }))
        .await;
    response
        .assert_created()
        .assert_json_path("token_type", "Bearer")
        .assert_json_path("user.email", "taylor@example.com");
    let token = response.json()["token"]
        .as_str()
        .expect("registration response includes a bearer token")
        .to_owned();

    app.post("/api/v1/email/verification-notification")
        .token(&token)
        .await
        .assert_ok()
        .assert_json(json!({ "message": "Verification email sent." }));

    mail.assert_queued_times::<VerificationEmail>(2);
    let verification_url = mail.queued::<VerificationEmail>()[0].mailable().url.clone();

    app.get(&verification_url)
        .await
        .assert_ok()
        .assert_json(json!({ "message": "Email verified." }));

    let user = User::first_where(User::email.eq("taylor@example.com"))
        .await?
        .expect("registration created the user");
    assert!(user.email_verified_at.is_some());

    Ok(())
}

#[laravel::test]
async fn users_can_log_in_view_their_profile_and_revoke_their_token(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let response = app
        .post("/api/v1/login")
        .json(json!({ "email": user.email, "password": "password" }))
        .await;

    response.assert_ok().assert_json_path("user.id", user.id);
    let token = response.json()["token"]
        .as_str()
        .expect("login response includes a bearer token")
        .to_owned();

    app.get("/api/v1/me")
        .token(&token)
        .await
        .assert_ok()
        .assert_json_path("email", user.email)
        .assert_json_missing_path("password");

    app.post("/api/v1/logout").token(&token).await.assert_ok();

    app.get("/api/v1/me").token(&token).await.assert_unauthorized();

    Ok(())
}

#[laravel::test]
async fn failed_logins_are_limited_per_email_and_ip(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    for _ in 0..5 {
        app.post("/api/v1/login")
            .json(json!({ "email": user.email, "password": "incorrect" }))
            .await
            .assert_status(422);
    }

    app.post("/api/v1/login")
        .json(json!({ "email": user.email, "password": "password" }))
        .await
        .assert_status(429);

    Ok(())
}

#[laravel::test]
async fn login_rejects_invalid_credentials(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/api/v1/login")
        .json(json!({ "email": user.email, "password": "incorrect" }))
        .await
        .assert_status(422)
        .assert_invalid(&["email"])
        .assert_json_missing_path("token");

    app.post("/api/v1/login")
        .json(json!({ "email": "nobody@example.com", "password": "password" }))
        .await
        .assert_status(422)
        .assert_invalid(&["email"])
        .assert_json_missing_path("token");

    Ok(())
}

#[laravel::test]
async fn login_and_registration_validate_their_input(app: Application) -> laravel::Result<()> {
    app.post("/api/v1/login")
        .json(json!({ "email": "not-an-email", "password": "" }))
        .await
        .assert_status(422)
        .assert_invalid(&["email", "password"]);

    let existing = User::factory().create().await?;

    app.post("/api/v1/register")
        .json(json!({
            "name": "Ada",
            "email": existing.email,
            "username": existing.username,
            "password": "password123",
            "password_confirmation": "different123",
        }))
        .await
        .assert_status(422)
        .assert_invalid(&["email", "username", "password"]);

    Ok(())
}

#[laravel::test]
async fn unverified_users_manage_their_account_but_cannot_access_information_requests(
    app: Application,
) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().unverified().create().await?;

    app.get("/api/v1/me").acting_as(&user).await.assert_ok();

    app.post("/api/v1/email/verification-notification")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_json(json!({ "message": "Verification email sent." }));
    mail.assert_queued_times::<VerificationEmail>(1);

    app.get("/api/v1/information-requests")
        .acting_as(&user)
        .await
        .assert_forbidden();

    app.post("/api/v1/information-requests")
        .acting_as(&user)
        .json(json!({
            "organization_id": 1,
            "subject": "Records",
            "request_body": "Please provide the public report.",
        }))
        .await
        .assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn verifying_the_email_unlocks_information_requests(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();

    let response = app
        .post("/api/v1/register")
        .json(json!({
            "name": "Ada",
            "email": "ada@example.com",
            "username": "ada",
            "password": "password123",
            "password_confirmation": "password123",
        }))
        .await;
    let token = response.json()["token"]
        .as_str()
        .expect("registration response includes a bearer token")
        .to_owned();

    app.get("/api/v1/information-requests")
        .token(&token)
        .await
        .assert_forbidden();

    let verification_url = mail.queued::<VerificationEmail>()[0].mailable().url.clone();

    app.get(&verification_url).await.assert_ok();

    app.get("/api/v1/information-requests")
        .token(&token)
        .await
        .assert_ok()
        .assert_json_count_at("data", 0);

    Ok(())
}

#[laravel::test]
async fn malformed_tampered_and_expired_tokens_are_rejected(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let response = app
        .post("/api/v1/login")
        .json(json!({ "email": user.email, "password": "password" }))
        .await;
    let token = response.json()["token"]
        .as_str()
        .expect("login response includes a bearer token")
        .to_owned();

    app.get("/api/v1/me")
        .token("not-a-valid-token")
        .await
        .assert_unauthorized();

    app.get("/api/v1/me")
        .token(format!("{token}x"))
        .await
        .assert_unauthorized();

    app.travel(31.days());

    app.get("/api/v1/me").token(&token).await.assert_unauthorized();

    Ok(())
}

#[laravel::test]
async fn password_reset_revokes_existing_tokens_and_is_single_use(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().create().await?;
    let token = login_token(&app, &user, "password").await?;

    app.post("/api/v1/forgot-password")
        .json(json!({ "email": "nobody@example.com" }))
        .await
        .assert_ok()
        .assert_json(json!({
            "message": "If that email has an account, we've sent a password reset token."
        }));

    app.post("/api/v1/forgot-password")
        .json(json!({ "email": user.email }))
        .await
        .assert_ok();

    let reset = mail.queued::<ApiPasswordResetEmail>()[0].mailable().clone();
    assert_eq!(reset.expires_in_minutes, 60);

    app.post("/api/v1/reset-password")
        .json(json!({
            "email": user.email,
            "token": "invalid-token",
            "password": "newpassword123",
            "password_confirmation": "newpassword123",
        }))
        .await
        .assert_status(422);

    app.post("/api/v1/reset-password")
        .json(json!({
            "email": user.email,
            "token": reset.token,
            "password": "newpassword123",
            "password_confirmation": "newpassword123",
        }))
        .await
        .assert_ok()
        .assert_json(json!({ "message": "Password has been reset." }));

    app.get("/api/v1/me").token(&token).await.assert_unauthorized();

    app.post("/api/v1/login")
        .json(json!({ "email": user.email, "password": "password" }))
        .await
        .assert_status(422);

    let new_token = login_token(&app, &user, "newpassword123").await?;
    app.get("/api/v1/me").token(&new_token).await.assert_ok();

    Ok(())
}

#[laravel::test]
async fn changing_password_and_email_revokes_other_tokens(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().create().await?;
    let current = login_token(&app, &user, "password").await?;
    let other = login_token(&app, &user, "password").await?;

    app.patch("/api/v1/me/password")
        .token(&current)
        .json(json!({
            "current_password": "wrong-password",
            "password": "newpassword123",
            "password_confirmation": "newpassword123",
        }))
        .await
        .assert_status(422)
        .assert_invalid(&["current_password"]);

    app.patch("/api/v1/me/password")
        .token(&current)
        .json(json!({
            "current_password": "password",
            "password": "newpassword123",
            "password_confirmation": "newpassword123",
        }))
        .await
        .assert_ok();

    app.get("/api/v1/me").token(&other).await.assert_unauthorized();
    app.get("/api/v1/me").token(&current).await.assert_ok();

    app.patch("/api/v1/me/email")
        .token(&current)
        .json(json!({
            "current_password": "newpassword123",
            "email": "Renamed@Example.com",
        }))
        .await
        .assert_ok()
        .assert_json_path("user.email", "renamed@example.com")
        .assert_json_path("user.email_verified_at", serde_json::Value::Null);
    mail.assert_queued_times::<VerificationEmail>(1);

    app.get("/api/v1/me").token(&current).await.assert_ok();

    Ok(())
}

#[laravel::test]
async fn tokens_can_be_listed_and_revoked_but_not_across_users(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let other_user = User::factory().create().await?;
    let current = login_token(&app, &user, "password").await?;
    let second = login_token(&app, &user, "password").await?;
    let foreign = login_token(&app, &other_user, "password").await?;

    let list = app.get("/api/v1/tokens").token(&current).await;
    list.assert_ok().assert_json_count_at("data", 2);
    let body = list.json().clone();
    let entries = body["data"].as_array().expect("token list");
    let current_id = entries
        .iter()
        .find(|entry| entry["is_current"].as_bool() == Some(true))
        .expect("current token is marked")["id"]
        .as_u64()
        .expect("token id");
    let second_id = entries
        .iter()
        .find(|entry| entry["id"].as_u64() != Some(current_id))
        .expect("second token is listed")["id"]
        .as_u64()
        .expect("token id");

    let foreign_list = app.get("/api/v1/tokens").token(&foreign).await;
    foreign_list.assert_ok();
    let foreign_id = foreign_list.json()["data"][0]["id"].as_u64().expect("foreign token id");

    app.delete(format!("/api/v1/tokens/{foreign_id}"))
        .token(&current)
        .await
        .assert_not_found();

    app.delete(format!("/api/v1/tokens/{second_id}"))
        .token(&current)
        .await
        .assert_status(204);

    app.get("/api/v1/me").token(&second).await.assert_unauthorized();

    app.post("/api/v1/logout-all").token(&current).await.assert_ok();

    app.get("/api/v1/me").token(&current).await.assert_unauthorized();

    Ok(())
}

#[laravel::test]
async fn suspended_and_anonymized_accounts_cannot_authenticate(app: Application) -> laravel::Result<()> {
    let suspended = User::factory().suspended().create().await?;
    app.post("/api/v1/login")
        .json(json!({ "email": suspended.email, "password": "password" }))
        .await
        .assert_status(422);
    app.get("/api/v1/me").acting_as(&suspended).await.assert_unauthorized();

    let anonymized = User::factory().anonymized().create().await?;
    app.post("/api/v1/login")
        .json(json!({ "email": anonymized.email, "password": "password" }))
        .await
        .assert_status(422);

    let user = User::factory().create().await?;
    let token = login_token(&app, &user, "password").await?;
    update!(User::query().filter(User::id.eq(user.id)) {
        suspended_at: Some(laravel::now().timestamp()),
    })
    .await?;
    app.get("/api/v1/me").token(&token).await.assert_unauthorized();

    Ok(())
}

#[laravel::test]
async fn users_can_anonymize_themselves_and_only_admins_can_anonymize_others(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let token = login_token(&app, &user, "password").await?;

    app.post(format!("/api/v1/users/{}/anonymize", user.id))
        .acting_as(&user)
        .await
        .assert_forbidden();

    app.post("/api/v1/me/anonymize")
        .token(&token)
        .json(json!({ "current_password": "password", "confirmation": "DELETE" }))
        .await
        .assert_status(422)
        .assert_invalid(&["confirmation"]);

    app.post("/api/v1/me/anonymize")
        .token(&token)
        .json(json!({ "current_password": "password", "confirmation": "ANONYMIZE" }))
        .await
        .assert_ok();

    app.get("/api/v1/me").token(&token).await.assert_unauthorized();

    let anonymized = User::find_or_fail(user.id).await?;
    assert!(anonymized.anonymized_at.is_some());
    assert!(anonymized.email.starts_with("anonymized+"));

    app.post("/api/v1/login")
        .json(json!({ "email": user.email, "password": "password" }))
        .await
        .assert_status(422);

    let target = User::factory().create().await?;
    let admin = User::factory().with_role(UserRole::Admin).create().await?;
    app.post(format!("/api/v1/users/{}/anonymize", target.id))
        .acting_as(&admin)
        .await
        .assert_ok();
    assert!(User::find_or_fail(target.id).await?.anonymized_at.is_some());

    Ok(())
}

#[laravel::test]
async fn public_profiles_hide_private_fields_and_roles_are_admin_only(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get(format!("/api/v1/users/{}", user.id))
        .await
        .assert_ok()
        .assert_json_path("id", user.id)
        .assert_json_missing_path("email")
        .assert_json_missing_path("password")
        .assert_json_missing_path("suspended_at");

    app.patch(format!("/api/v1/users/{}/role", user.id))
        .acting_as(&user)
        .json(json!({ "role": "editor" }))
        .await
        .assert_forbidden();

    let admin = User::factory().with_role(UserRole::Admin).create().await?;
    app.patch(format!("/api/v1/users/{}/role", user.id))
        .acting_as(&admin)
        .json(json!({ "role": "editor" }))
        .await
        .assert_ok()
        .assert_json_path("role", "editor");

    app.patch(format!("/api/v1/users/{}/role", admin.id))
        .acting_as(&admin)
        .json(json!({ "role": "citizen" }))
        .await
        .assert_forbidden();

    Ok(())
}
