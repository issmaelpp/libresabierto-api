use app::models::{
    InformationRequest, InformationRequestEvent, InformationRequestEventKind, InformationRequestStatus, Organization,
    OrganizationKind, User,
};
use laravel::model::{create, update};
use laravel::testing::prelude::*;

use app::models::UserRole;

async fn create_organization(name: &str) -> laravel::Result<Organization> {
    create!(Organization {
        name,
        slug: name.to_lowercase().replace(' ', "-"),
        kind: OrganizationKind::State,
        parent_id: None::<u64>,
        website: None::<String>,
        description: None::<String>,
    })
    .await
}

#[laravel::test]
async fn requesters_can_create_list_show_and_record_events(app: Application) -> laravel::Result<()> {
    let organization = create_organization("National Office").await?;
    let requester = User::factory().create().await?;
    let other_user = User::factory().create().await?;
    let response = app
        .post("/api/v1/information-requests")
        .acting_as(&requester)
        .json(json!({
            "organization_id": organization.id,
            "subject": "Access to public records",
            "request_body": "Please provide the public report.",
            "legal_basis": "Freedom of information law",
        }))
        .await;

    response
        .assert_created()
        .assert_json_path("information_request.status", "submitted")
        .assert_json_path("event.kind", "submitted");
    let request_id = response.json()["information_request"]["id"]
        .as_u64()
        .expect("creation response includes the request ID");

    app.get("/api/v1/information-requests")
        .acting_as(&requester)
        .await
        .assert_ok()
        .assert_json_count_at("data", 1)
        .assert_json_path("data.0.id", request_id);

    app.get("/api/v1/information-requests")
        .acting_as(&other_user)
        .await
        .assert_ok()
        .assert_json_count_at("data", 0);

    app.get(format!("/api/v1/information-requests/{request_id}"))
        .acting_as(&other_user)
        .await
        .assert_not_found();

    app.post(format!("/api/v1/information-requests/{request_id}/events"))
        .acting_as(&other_user)
        .json(json!({ "kind": "answered", "note": "Response received." }))
        .await
        .assert_not_found();

    app.post(format!("/api/v1/information-requests/{request_id}/events"))
        .acting_as(&requester)
        .json(json!({ "kind": "answered", "note": "Response received." }))
        .await
        .assert_created()
        .assert_json_path("kind", "answered");

    app.post(format!("/api/v1/information-requests/{request_id}/events"))
        .acting_as(&requester)
        .json(json!({
            "kind": "deadline_extended",
            "new_due_at": "2027-01-15T00:00:00Z",
        }))
        .await
        .assert_created()
        .assert_json_path("kind", "deadline_extended");

    app.get(format!("/api/v1/information-requests/{request_id}"))
        .acting_as(&requester)
        .await
        .assert_ok()
        .assert_json_path("organization.id", organization.id)
        .assert_json_count_at("events", 3);

    let information_request = InformationRequest::find_or_fail(request_id).await?;
    assert_eq!(information_request.status, InformationRequestStatus::Answered);
    assert!(information_request.answered_at.is_some());
    assert!(information_request.due_at.is_some());

    let events = InformationRequestEvent::query()
        .filter(InformationRequestEvent::information_request_id.eq(request_id))
        .get()
        .await?;
    assert_eq!(events.len(), 3);
    assert_eq!(events[1].created_by_id, requester.id);
    assert_eq!(events[1].kind, InformationRequestEventKind::Answered);

    Ok(())
}

#[laravel::test]
async fn information_request_inputs_are_validated(app: Application) -> laravel::Result<()> {
    let organization = create_organization("Public Records Office").await?;
    let requester = User::factory().create().await?;

    app.post("/api/v1/information-requests")
        .acting_as(&requester)
        .json(json!({}))
        .await
        .assert_status(422)
        .assert_invalid(&["organization_id", "subject", "request_body"]);

    app.post("/api/v1/information-requests")
        .acting_as(&requester)
        .json(json!({
            "organization_id": 9_999_999,
            "subject": "Records",
            "request_body": "Please provide the public report.",
        }))
        .await
        .assert_status(422)
        .assert_invalid(&["organization_id"]);

    let response = app
        .post("/api/v1/information-requests")
        .acting_as(&requester)
        .json(json!({
            "organization_id": organization.id,
            "subject": "Records",
            "request_body": "Please provide the public report.",
        }))
        .await;
    let request_id = response.json()["information_request"]["id"]
        .as_u64()
        .expect("creation response includes the request ID");

    app.post(format!("/api/v1/information-requests/{request_id}/events"))
        .acting_as(&requester)
        .json(json!({ "kind": "deadline_extended" }))
        .await
        .assert_status(422)
        .assert_invalid(&["new_due_at"]);

    app.post(format!("/api/v1/information-requests/{request_id}/events"))
        .acting_as(&requester)
        .json(json!({ "kind": "unknown" }))
        .await
        .assert_status(422)
        .assert_invalid(&["kind"]);

    app.post(format!("/api/v1/information-requests/{request_id}/events"))
        .acting_as(&requester)
        .json(json!({ "kind": "note" }))
        .await
        .assert_status(422)
        .assert_invalid(&["note"]);

    app.post(format!("/api/v1/information-requests/{request_id}/events"))
        .acting_as(&requester)
        .json(json!({ "kind": "answered", "new_due_at": "2027-01-15T00:00:00Z" }))
        .await
        .assert_status(422)
        .assert_invalid(&["new_due_at"]);

    let information_request = InformationRequest::find_or_fail(request_id).await?;
    assert_eq!(information_request.status, InformationRequestStatus::Submitted);

    let events = InformationRequestEvent::query()
        .filter(InformationRequestEvent::information_request_id.eq(request_id))
        .get()
        .await?;
    assert_eq!(events.len(), 1);

    Ok(())
}

#[laravel::test]
async fn information_requests_require_a_verified_email(app: Application) -> laravel::Result<()> {
    let organization = create_organization("Records Office").await?;
    let unverified = User::factory().unverified().create().await?;

    app.get("/api/v1/information-requests")
        .acting_as(&unverified)
        .await
        .assert_forbidden();

    app.post("/api/v1/information-requests")
        .acting_as(&unverified)
        .json(json!({
            "organization_id": organization.id,
            "subject": "Records",
            "request_body": "Please provide the public report.",
        }))
        .await
        .assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn information_request_routes_require_authentication(app: Application) {
    app.get("/api/v1/information-requests").await.assert_unauthorized();

    app.get("/api/v1/information-requests")
        .token("not-a-valid-token")
        .await
        .assert_unauthorized();

    app.post("/api/v1/information-requests")
        .json(json!({
            "organization_id": 1,
            "subject": "Records",
            "request_body": "Please provide the public report.",
        }))
        .await
        .assert_unauthorized();
}

#[laravel::test]
async fn draft_requests_can_be_edited_and_deleted_but_submitted_ones_cannot(app: Application) -> laravel::Result<()> {
    let organization = create_organization("Draft Office").await?;
    let requester = User::factory().create().await?;
    let other_user = User::factory().create().await?;

    let response = app
        .post("/api/v1/information-requests")
        .acting_as(&requester)
        .json(json!({
            "organization_id": organization.id,
            "subject": "Draft records",
            "request_body": "Draft body.",
            "is_draft": true,
        }))
        .await;
    response
        .assert_created()
        .assert_json_path("information_request.status", "draft");
    let request_id = response.json()["information_request"]["id"]
        .as_u64()
        .expect("creation response includes the request ID");

    app.patch(format!("/api/v1/information-requests/{request_id}"))
        .acting_as(&other_user)
        .json(json!({ "subject": "Hijacked" }))
        .await
        .assert_not_found();

    app.patch(format!("/api/v1/information-requests/{request_id}"))
        .acting_as(&requester)
        .json(json!({ "subject": "Updated draft" }))
        .await
        .assert_ok()
        .assert_json_path("subject", "Updated draft");

    app.post(format!("/api/v1/information-requests/{request_id}/events"))
        .acting_as(&requester)
        .json(json!({ "kind": "submitted" }))
        .await
        .assert_created();

    app.patch(format!("/api/v1/information-requests/{request_id}"))
        .acting_as(&requester)
        .json(json!({ "subject": "Too late" }))
        .await
        .assert_status(409);

    app.delete(format!("/api/v1/information-requests/{request_id}"))
        .acting_as(&requester)
        .await
        .assert_status(409);

    let draft = app
        .post("/api/v1/information-requests")
        .acting_as(&requester)
        .json(json!({
            "organization_id": organization.id,
            "subject": "Disposable draft",
            "request_body": "Draft body.",
            "is_draft": true,
        }))
        .await;
    draft.assert_created();
    let draft_id = draft.json()["information_request"]["id"]
        .as_u64()
        .expect("creation response includes the request ID");

    app.delete(format!("/api/v1/information-requests/{draft_id}"))
        .acting_as(&requester)
        .await
        .assert_status(204);

    app.get(format!("/api/v1/information-requests/{draft_id}"))
        .acting_as(&requester)
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test]
async fn hidden_requests_are_excluded_from_the_owner_list(app: Application) -> laravel::Result<()> {
    let organization = create_organization("Hidden Office").await?;
    let requester = User::factory().create().await?;

    let response = app
        .post("/api/v1/information-requests")
        .acting_as(&requester)
        .json(json!({
            "organization_id": organization.id,
            "subject": "Hidden records",
            "request_body": "Please provide the public report.",
        }))
        .await;
    response.assert_created();
    let request_id = response.json()["information_request"]["id"]
        .as_u64()
        .expect("creation response includes the request ID");

    update!(InformationRequest::query().filter(InformationRequest::id.eq(request_id)) {
        hidden_at: Some(laravel::now().timestamp()),
    })
    .await?;

    app.get("/api/v1/information-requests")
        .acting_as(&requester)
        .await
        .assert_ok()
        .assert_json_count_at("data", 0);

    app.get(format!("/api/v1/information-requests/{request_id}"))
        .acting_as(&requester)
        .await
        .assert_not_found();

    let moderator = User::factory().with_role(UserRole::Moderator).create().await?;
    app.get(format!("/api/v1/information-requests/{request_id}"))
        .acting_as(&moderator)
        .await
        .assert_ok();

    Ok(())
}
