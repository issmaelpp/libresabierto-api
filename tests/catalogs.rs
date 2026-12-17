use app::models::{User, UserRole};
use laravel::testing::prelude::*;

#[laravel::test]
async fn catalogs_are_admin_managed_with_update_support(app: Application) -> laravel::Result<()> {
    let admin = User::factory().with_role(UserRole::Admin).create().await?;
    let citizen = User::factory().create().await?;
    let collaborator = User::factory().with_role(UserRole::Collaborator).create().await?;

    app.post("/api/v1/zones")
        .acting_as(&citizen)
        .json(json!({ "name": "Springfield", "kind": "city" }))
        .await
        .assert_forbidden();

    let zone = app
        .post("/api/v1/zones")
        .acting_as(&admin)
        .json(json!({ "name": "Springfield", "kind": "city" }))
        .await;
    zone.assert_created();
    let zone_id = zone.json()["id"].as_u64().expect("zone ID");

    app.patch(format!("/api/v1/zones/{zone_id}"))
        .acting_as(&citizen)
        .json(json!({ "name": "Shelbyville" }))
        .await
        .assert_forbidden();

    app.patch(format!("/api/v1/zones/{zone_id}"))
        .acting_as(&admin)
        .json(json!({ "name": "Shelbyville" }))
        .await
        .assert_ok()
        .assert_json_path("name", "Shelbyville");

    let tag = app
        .post("/api/v1/tags")
        .acting_as(&collaborator)
        .json(json!({ "name": "budget" }))
        .await;
    tag.assert_created();
    let tag_id = tag.json()["id"].as_u64().expect("tag ID");

    app.patch(format!("/api/v1/tags/{tag_id}"))
        .acting_as(&collaborator)
        .json(json!({ "name": "spending" }))
        .await
        .assert_forbidden();

    app.patch(format!("/api/v1/tags/{tag_id}"))
        .acting_as(&admin)
        .json(json!({ "name": "spending" }))
        .await
        .assert_ok()
        .assert_json_path("name", "spending");

    app.delete(format!("/api/v1/zones/{zone_id}"))
        .acting_as(&admin)
        .await
        .assert_status(204);

    app.get("/api/v1/zones").await.assert_ok().assert_json_path("total", 0);

    app.patch(format!("/api/v1/zones/{zone_id}"))
        .acting_as(&admin)
        .json(json!({ "name": "Revived" }))
        .await
        .assert_not_found();

    Ok(())
}
