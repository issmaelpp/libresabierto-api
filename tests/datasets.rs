use app::models::{Organization, OrganizationKind, User, UserRole};
use laravel::model::create;
use laravel::testing::prelude::*;

async fn create_information_request(app: &Application, requester: &User, subject: &str) -> laravel::Result<u64> {
    let organization = create!(Organization {
        name: subject,
        slug: subject.to_lowercase().replace(' ', "-"),
        kind: OrganizationKind::State,
        parent_id: None::<u64>,
        website: None::<String>,
        description: None::<String>,
    })
    .await?;

    let response = app
        .post("/api/v1/information-requests")
        .acting_as(requester)
        .json(json!({
            "organization_id": organization.id,
            "subject": subject,
            "request_body": "Please provide the dataset.",
        }))
        .await;
    response.assert_created();

    Ok(response.json()["information_request"]["id"]
        .as_u64()
        .expect("creation response includes the request ID"))
}

#[laravel::test]
async fn datasets_publish_with_versions_and_resources(app: Application) -> laravel::Result<()> {
    let owner = User::factory().with_role(UserRole::Collaborator).create().await?;
    let citizen = User::factory().create().await?;

    app.post("/api/v1/datasets")
        .acting_as(&citizen)
        .json(json!({ "title": "Citizen data" }))
        .await
        .assert_forbidden();

    let created = app
        .post("/api/v1/datasets")
        .acting_as(&owner)
        .json(json!({ "title": "Open data" }))
        .await;
    created.assert_created().assert_json_path("status", "draft");
    let dataset_id = created.json()["id"].as_u64().expect("dataset ID");

    app.get(format!("/api/v1/datasets/{dataset_id}"))
        .await
        .assert_not_found();

    let version = app
        .post(format!("/api/v1/datasets/{dataset_id}/versions"))
        .acting_as(&owner)
        .json(json!({ "version_label": "2026-01" }))
        .await;
    version.assert_created();
    let version_id = version.json()["id"].as_u64().expect("version ID");

    app.post(format!("/api/v1/datasets/{dataset_id}/versions"))
        .acting_as(&owner)
        .json(json!({ "version_label": "2026-01" }))
        .await
        .assert_status(409);

    app.post(format!("/api/v1/datasets/{dataset_id}/versions/{version_id}/resources"))
        .acting_as(&owner)
        .json(json!({ "name": "CSV extract", "download_url": "https://example.com/data.csv" }))
        .await
        .assert_created();

    let other = app
        .post("/api/v1/datasets")
        .acting_as(&owner)
        .json(json!({ "title": "Other data" }))
        .await;
    other.assert_created();
    let other_id = other.json()["id"].as_u64().expect("dataset ID");

    app.post(format!("/api/v1/datasets/{other_id}/versions/{version_id}/resources"))
        .acting_as(&owner)
        .json(json!({ "name": "Misfiled", "download_url": "https://example.com/data.csv" }))
        .await
        .assert_not_found();

    app.post(format!("/api/v1/datasets/{dataset_id}/publication"))
        .acting_as(&owner)
        .await
        .assert_ok()
        .assert_json_path("status", "published");

    app.get(format!("/api/v1/datasets/{dataset_id}")).await.assert_ok();

    assert_eq!(User::find_or_fail(owner.id).await?.reputation_points, 10);

    Ok(())
}

#[laravel::test]
async fn datasets_cannot_link_another_users_information_request(app: Application) -> laravel::Result<()> {
    let owner = User::factory().with_role(UserRole::Collaborator).create().await?;
    let requester = User::factory().create().await?;

    let foreign_request = create_information_request(&app, &requester, "Foreign records office").await?;

    app.post("/api/v1/datasets")
        .acting_as(&owner)
        .json(json!({
            "title": "Alien data",
            "information_request_id": foreign_request,
        }))
        .await
        .assert_status(422)
        .assert_invalid(&["information_request_id"]);

    let own_request = create_information_request(&app, &owner, "Own records office").await?;

    app.post("/api/v1/datasets")
        .acting_as(&owner)
        .json(json!({
            "title": "Sourced data",
            "information_request_id": own_request,
        }))
        .await
        .assert_created()
        .assert_json_path("information_request_id", own_request);

    Ok(())
}
