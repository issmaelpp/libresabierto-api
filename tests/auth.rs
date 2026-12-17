use app::models::User;
use laravel::auth::VerificationEmail;
use laravel::mail;
use laravel::testing::prelude::*;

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
