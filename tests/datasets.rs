use app::models::{License, Organization, OrganizationKind, User, UserRole};
use laravel::model::create;
use laravel::storage;
use laravel::testing::prelude::*;
use sha2::{Digest, Sha256};

const ZERO_SHA256: &str = "sha256:0000000000000000000000000000000000000000000000000000000000000000";

fn sha256_checksum(contents: &[u8]) -> String {
    format!("sha256:{}", hex::encode(Sha256::digest(contents)))
}

async fn login_token(app: &Application, user: &User) -> laravel::Result<String> {
    let response = app
        .post("/api/v1/login")
        .json(json!({ "email": user.email, "password": "password" }))
        .await;
    response.assert_ok();

    Ok(response.json()["token"]
        .as_str()
        .expect("login response includes a bearer token")
        .to_owned())
}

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
        .json(json!({
            "name": "CSV extract",
            "download_url": "https://example.com/data.csv",
            "checksum": ZERO_SHA256,
        }))
        .await
        .assert_created()
        .assert_json_path("checksum", ZERO_SHA256);

    let other = app
        .post("/api/v1/datasets")
        .acting_as(&owner)
        .json(json!({ "title": "Other data" }))
        .await;
    other.assert_created();
    let other_id = other.json()["id"].as_u64().expect("dataset ID");

    app.post(format!("/api/v1/datasets/{other_id}/versions/{version_id}/resources"))
        .acting_as(&owner)
        .json(json!({
            "name": "Misfiled",
            "download_url": "https://example.com/data.csv",
            "checksum": ZERO_SHA256,
        }))
        .await
        .assert_not_found();

    app.post(format!("/api/v1/datasets/{dataset_id}/publication"))
        .acting_as(&owner)
        .await
        .assert_ok()
        .assert_json_path("status", "published");

    app.get(format!("/api/v1/datasets/{dataset_id}"))
        .await
        .assert_ok()
        .assert_json_path("versions.0.id", version_id)
        .assert_json_path("versions.0.sealed", true)
        .assert_json_missing_path("versions.0.resources.0.storage_path");

    assert_eq!(User::find_or_fail(owner.id).await?.reputation_points, 10);

    Ok(())
}

#[laravel::test]
async fn dataset_versions_are_sealed_and_traceable(app: Application) -> laravel::Result<()> {
    let owner = User::factory().with_role(UserRole::Collaborator).create().await?;
    let citizen = User::factory().create().await?;
    let owner_token = login_token(&app, &owner).await?;

    let dataset = app
        .post("/api/v1/datasets")
        .acting_as(&owner)
        .json(json!({ "title": "Versioned data" }))
        .await;
    dataset.assert_created();
    let dataset_id = dataset.json()["id"].as_u64().expect("dataset ID");

    let first = app
        .post(format!("/api/v1/datasets/{dataset_id}/versions"))
        .acting_as(&owner)
        .json(json!({ "version_label": "v1" }))
        .await;
    first.assert_created();
    let first_id = first.json()["id"].as_u64().expect("version ID");

    app.post(format!("/api/v1/datasets/{dataset_id}/versions/{first_id}/resources"))
        .acting_as(&owner)
        .json(json!({
            "name": "No checksum",
            "download_url": "https://example.com/data.csv",
        }))
        .await
        .assert_status(422)
        .assert_invalid(&["checksum"]);

    app.post(format!("/api/v1/datasets/{dataset_id}/versions/{first_id}/resources"))
        .acting_as(&owner)
        .json(json!({
            "name": "Bad checksum",
            "download_url": "https://example.com/data.csv",
            "checksum": "sha256:not-hex",
        }))
        .await
        .assert_status(422)
        .assert_invalid(&["checksum"]);

    let normalized = format!("SHA256:{}", "A".repeat(64));
    app.post(format!("/api/v1/datasets/{dataset_id}/versions/{first_id}/resources"))
        .acting_as(&owner)
        .json(json!({
            "name": "First resource",
            "download_url": "https://example.com/v1.csv",
            "checksum": normalized,
        }))
        .await
        .assert_created()
        .assert_json_path("checksum", format!("sha256:{}", "a".repeat(64)));

    app.post(format!("/api/v1/datasets/{dataset_id}/publication"))
        .acting_as(&owner)
        .await
        .assert_ok();

    app.post(format!("/api/v1/datasets/{dataset_id}/versions/{first_id}/resources"))
        .acting_as(&owner)
        .json(json!({
            "name": "Late resource",
            "download_url": "https://example.com/late.csv",
            "checksum": ZERO_SHA256,
        }))
        .await
        .assert_status(409);

    app.post(format!("/api/v1/datasets/{dataset_id}/versions/{first_id}/publication"))
        .acting_as(&owner)
        .await
        .assert_status(409);

    app.get(format!("/api/v1/datasets/{dataset_id}/versions/{first_id}/manifest"))
        .await
        .assert_ok()
        .assert_json_path("sealed", true)
        .assert_json_path("version.id", first_id)
        .assert_json_missing_path("version.resources.0.storage_path");

    let second = app
        .post(format!("/api/v1/datasets/{dataset_id}/versions"))
        .acting_as(&owner)
        .json(json!({ "version_label": "v2" }))
        .await;
    second.assert_created();
    let second_id = second.json()["id"].as_u64().expect("version ID");
    assert_eq!(second.json()["previous_version_id"].as_u64(), Some(first_id));

    app.get(format!("/api/v1/datasets/{dataset_id}/versions/{second_id}"))
        .acting_as(&citizen)
        .await
        .assert_not_found();

    app.get(format!("/api/v1/datasets/{dataset_id}/versions/{second_id}"))
        .token(&owner_token)
        .await
        .assert_ok()
        .assert_json_path("predecessor.id", first_id)
        .assert_json_path("successor", serde_json::Value::Null);

    app.get(format!("/api/v1/datasets/{dataset_id}"))
        .token(&owner_token)
        .await
        .assert_ok()
        .assert_json_path("versions.0.id", second_id)
        .assert_json_path("versions.1.id", first_id);

    app.get(format!("/api/v1/datasets/{dataset_id}"))
        .await
        .assert_ok()
        .assert_json_path("versions.0.id", first_id)
        .assert_json_missing_path("versions.1");

    app.post(format!(
        "/api/v1/datasets/{dataset_id}/versions/{second_id}/publication"
    ))
    .acting_as(&owner)
    .await
    .assert_ok();

    app.get(format!("/api/v1/datasets/{dataset_id}/versions/{second_id}/manifest"))
        .await
        .assert_ok()
        .assert_json_path("predecessor.id", first_id)
        .assert_json_path("successor", serde_json::Value::Null);

    app.get(format!("/api/v1/datasets/{dataset_id}/versions/{first_id}/manifest"))
        .await
        .assert_ok()
        .assert_json_path("predecessor", serde_json::Value::Null)
        .assert_json_path("successor.id", second_id);

    app.delete(format!("/api/v1/datasets/{dataset_id}/publication"))
        .acting_as(&owner)
        .await
        .assert_ok()
        .assert_json_path("status", "archived");

    app.post(format!("/api/v1/datasets/{dataset_id}/versions"))
        .acting_as(&owner)
        .json(json!({ "version_label": "v3" }))
        .await
        .assert_status(409);

    app.post(format!("/api/v1/datasets/{dataset_id}/versions/{second_id}/resources"))
        .acting_as(&owner)
        .json(json!({
            "name": "Archived resource",
            "download_url": "https://example.com/archived.csv",
            "checksum": ZERO_SHA256,
        }))
        .await
        .assert_status(409);

    Ok(())
}

#[laravel::test]
async fn open_data_can_be_searched_downloaded_and_verified(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let owner = User::factory().with_role(UserRole::Collaborator).create().await?;

    let organization = create!(Organization {
        name: "Open Records Office",
        slug: "open-records-office",
        kind: OrganizationKind::State,
        parent_id: None::<u64>,
        website: Some("https://records.example.org"),
        description: None::<String>,
    })
    .await?;
    let license = create!(License {
        name: "Creative Commons Attribution 4.0",
        spdx_id: Some("CC-BY-4.0"),
        url: Some("https://creativecommons.org/licenses/by/4.0/"),
        allows_commercial_use: true,
        allows_modifications: true,
    })
    .await?;

    let contents = b"id,name\n1,Ada\n";
    disk.put("datasets/example.csv", contents.as_slice()).await?;

    let dataset = app
        .post("/api/v1/datasets")
        .acting_as(&owner)
        .json(json!({
            "title": "Budget records 2026",
            "description": "Annual municipal budget in machine readable form",
            "organization_id": organization.id,
            "license_id": license.id,
            "origin": "official_publication",
            "source_url": "https://records.example.org/budget-2026",
        }))
        .await;
    dataset.assert_created();
    let dataset_id = dataset.json()["id"].as_u64().expect("dataset ID");

    let version = app
        .post(format!("/api/v1/datasets/{dataset_id}/versions"))
        .acting_as(&owner)
        .json(json!({ "version_label": "2026-12" }))
        .await;
    version.assert_created();
    let version_id = version.json()["id"].as_u64().expect("version ID");

    let local_resource = app
        .post(format!("/api/v1/datasets/{dataset_id}/versions/{version_id}/resources"))
        .acting_as(&owner)
        .json(json!({
            "name": "budget-2026.csv",
            "format": "csv",
            "mime_type": "text/csv",
            "storage_path": "datasets/example.csv",
            "size_bytes": contents.len(),
            "checksum": sha256_checksum(contents),
        }))
        .await;
    local_resource.assert_created();
    let local_resource_id = local_resource.json()["id"].as_u64().expect("resource ID");

    let external_resource = app
        .post(format!("/api/v1/datasets/{dataset_id}/versions/{version_id}/resources"))
        .acting_as(&owner)
        .json(json!({
            "name": "external.csv",
            "download_url": "https://records.example.org/budget-2026.csv",
            "checksum": ZERO_SHA256,
        }))
        .await;
    external_resource.assert_created();
    let external_resource_id = external_resource.json()["id"].as_u64().expect("resource ID");

    app.get(format!(
        "/api/v1/datasets/{dataset_id}/versions/{version_id}/resources/{local_resource_id}/download"
    ))
    .await
    .assert_not_found();

    app.post(format!("/api/v1/datasets/{dataset_id}/publication"))
        .acting_as(&owner)
        .await
        .assert_ok();

    let listing = app
        .get(format!(
            "/api/v1/datasets?q=budget&license_id={}&origin=official_publication",
            license.id
        ))
        .await;
    listing
        .assert_ok()
        .assert_json_path("total", 1)
        .assert_json_path("data.0.id", dataset_id)
        .assert_json_path("data.0.title", "Budget records 2026");

    app.get("/api/v1/datasets?q=does-not-exist")
        .await
        .assert_ok()
        .assert_json_path("total", 0);

    let detail = app.get(format!("/api/v1/datasets/{dataset_id}")).await;
    detail
        .assert_ok()
        .assert_json_path("dataset.organization.name", "Open Records Office")
        .assert_json_path("dataset.license.spdx_id", "CC-BY-4.0")
        .assert_json_path("dataset.provenance.origin", "official_publication")
        .assert_json_path(
            "dataset.provenance.source_url",
            "https://records.example.org/budget-2026",
        )
        .assert_json_path("versions.0.sealed", true)
        .assert_json_missing_path("versions.0.resources.0.storage_path")
        .assert_json_missing_path("versions.0.resources.0.storage_path");

    let download = app
        .get(format!(
            "/api/v1/datasets/{dataset_id}/versions/{version_id}/resources/{local_resource_id}/download"
        ))
        .await;
    download
        .assert_ok()
        .assert_download("budget-2026.csv")
        .assert_header_contains("content-type", "text/csv");
    assert_eq!(download.text().as_bytes(), contents.as_slice());

    app.get(format!(
        "/api/v1/datasets/{dataset_id}/versions/{version_id}/resources/{external_resource_id}/download"
    ))
    .await
    .assert_redirect_to("https://records.example.org/budget-2026.csv");

    app.get(format!(
        "/api/v1/datasets/{dataset_id}/versions/{version_id}/resources/{local_resource_id}/verification"
    ))
    .await
    .assert_ok()
    .assert_json_path("verification_method", "local_storage")
    .assert_json_path("checksum_matches", true)
    .assert_json_path("size_matches", true)
    .assert_json_path("verified", true);

    disk.put("datasets/example.csv", b"tampered".as_slice()).await?;
    app.get(format!(
        "/api/v1/datasets/{dataset_id}/versions/{version_id}/resources/{local_resource_id}/verification"
    ))
    .await
    .assert_ok()
    .assert_json_path("checksum_matches", false)
    .assert_json_path("size_matches", false)
    .assert_json_path("verified", false);

    app.get(format!(
        "/api/v1/datasets/{dataset_id}/versions/{version_id}/resources/{external_resource_id}/verification"
    ))
    .await
    .assert_ok()
    .assert_json_path("verification_method", "external_url")
    .assert_json_path("declared_checksum", ZERO_SHA256)
    .assert_json_path("actual_checksum", serde_json::Value::Null)
    .assert_json_path("verified", serde_json::Value::Null);

    // The second extract points to the same missing resource only after publishing remains OK.
    app.get(format!(
        "/api/v1/datasets/{dataset_id}/versions/{version_id}/resources/{local_resource_id}/verification"
    ))
    .await
    .assert_ok();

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
