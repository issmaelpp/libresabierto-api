use laravel::testing::prelude::*;

#[laravel::test]
async fn the_api_reports_laravels_version(app: Application) {
    app.get("/api/v1/version")
        .await
        .assert_ok()
        .assert_json(json!({ "laravel": laravel::VERSION }));
}

#[laravel::test]
async fn the_authenticated_user_route_requires_a_valid_bearer_token(app: Application) {
    app.get("/api/v1/me").await.assert_unauthorized();
}
