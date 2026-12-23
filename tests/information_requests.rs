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

async fn create_submitted_request(
    app: &Application,
    requester: &User,
    organization_id: u64,
    subject: &str,
) -> laravel::Result<u64> {
    let response = app
        .post("/api/v1/information-requests")
        .acting_as(requester)
        .json(json!({
            "organization_id": organization_id,
            "subject": subject,
            "request_body": "Please provide the public report.",
        }))
        .await;
    response.assert_created();
    Ok(response.json()["information_request"]["id"]
        .as_u64()
        .expect("creation response includes the request ID"))
}

#[laravel::test]
async fn request_owners_can_attach_list_and_show_request_and_response_documents(
    app: Application,
) -> laravel::Result<()> {
    let organization = create_organization("Documents Office").await?;
    let requester = User::factory().create().await?;
    let other_user = User::factory().create().await?;
    let moderator = User::factory().with_role(UserRole::Moderator).create().await?;
    let request_id = create_submitted_request(&app, &requester, organization.id, "Documented records").await?;

    app.post(format!("/api/v1/information-requests/{request_id}/documents"))
        .acting_as(&other_user)
        .json(json!({
            "title": "Alien request document",
            "storage_path": "requests/alien.pdf",
            "kind": "request",
        }))
        .await
        .assert_not_found();

    app.post(format!("/api/v1/information-requests/{request_id}/documents"))
        .acting_as(&requester)
        .json(json!({ "kind": "request" }))
        .await
        .assert_status(422)
        .assert_invalid(&["title", "storage_path"]);

    let request_document = app
        .post(format!("/api/v1/information-requests/{request_id}/documents"))
        .acting_as(&requester)
        .json(json!({
            "title": "Original request",
            "storage_path": "requests/original-request.pdf",
            "mime_type": "application/pdf",
            "size_bytes": 1024,
            "kind": "request",
        }))
        .await;
    request_document
        .assert_created()
        .assert_json_path("kind", "request")
        .assert_json_path("title", "Original request");
    let document_id = request_document.json()["id"].as_u64().expect("document ID");

    app.post(format!("/api/v1/information-requests/{request_id}/documents"))
        .acting_as(&requester)
        .json(json!({
            "title": "Public response",
            "storage_path": "responses/public-response.pdf",
            "mime_type": "application/pdf",
            "size_bytes": 2048,
            "received_at": "2027-01-10T00:00:00Z",
            "kind": "response",
        }))
        .await
        .assert_created()
        .assert_json_path("kind", "response");

    let listed = app
        .get(format!("/api/v1/information-requests/{request_id}/documents"))
        .acting_as(&requester)
        .await;
    listed.assert_ok();
    let documents = listed.json();
    assert_eq!(documents.as_array().expect("documents array").len(), 2);
    assert_eq!(documents[0]["title"], "Original request");
    assert_eq!(documents[1]["title"], "Public response");

    app.get(format!(
        "/api/v1/information-requests/{request_id}/documents/{document_id}"
    ))
    .acting_as(&requester)
    .await
    .assert_ok()
    .assert_json_path("title", "Original request")
    .assert_json_path("storage_path", "requests/original-request.pdf");

    app.get(format!("/api/v1/information-requests/{request_id}/documents"))
        .acting_as(&other_user)
        .await
        .assert_not_found();

    app.get(format!("/api/v1/information-requests/{request_id}/documents"))
        .acting_as(&moderator)
        .await
        .assert_ok();

    let other_request_id =
        create_submitted_request(&app, &requester, organization.id, "Other documented records").await?;
    app.get(format!(
        "/api/v1/information-requests/{other_request_id}/documents/{document_id}"
    ))
    .acting_as(&requester)
    .await
    .assert_not_found();

    app.get(format!("/api/v1/information-requests/{request_id}"))
        .acting_as(&requester)
        .await
        .assert_ok()
        .assert_json_count_at("documents", 2)
        .assert_json_path("documents.0.id", document_id);

    Ok(())
}

#[laravel::test]
async fn public_requests_are_sanitized_and_can_be_unpublished_or_hidden(app: Application) -> laravel::Result<()> {
    let organization = create_organization("Transparency Office").await?;
    let requester = User::factory().create().await?;
    let other_user = User::factory().create().await?;
    let request_id = create_submitted_request(&app, &requester, organization.id, "Public records").await?;

    app.post(format!("/api/v1/information-requests/{request_id}/publication"))
        .acting_as(&other_user)
        .await
        .assert_not_found();

    let draft = app
        .post("/api/v1/information-requests")
        .acting_as(&requester)
        .json(json!({
            "organization_id": organization.id,
            "subject": "Draft public records",
            "request_body": "Draft body.",
            "is_draft": true,
        }))
        .await;
    let draft_id = draft.json()["information_request"]["id"]
        .as_u64()
        .expect("draft request ID");
    app.post(format!("/api/v1/information-requests/{draft_id}/publication"))
        .acting_as(&requester)
        .await
        .assert_status(409);

    app.post(format!("/api/v1/information-requests/{request_id}/documents"))
        .acting_as(&requester)
        .json(json!({
            "title": "Response file",
            "storage_path": "responses/private-path.pdf",
            "kind": "response",
        }))
        .await
        .assert_created();

    let publication = app
        .post(format!("/api/v1/information-requests/{request_id}/publication"))
        .acting_as(&requester)
        .await;
    publication.assert_ok();
    let public_url = publication.json()["public_url"]
        .as_str()
        .expect("publication returns an opaque public URL token")
        .to_owned();

    app.post(format!("/api/v1/information-requests/{request_id}/publication"))
        .acting_as(&requester)
        .await
        .assert_status(409);

    let public_response = app
        .get(format!("/api/v1/information-requests/public/{public_url}"))
        .await;
    public_response
        .assert_ok()
        .assert_json_path("information_request.subject", "Public records")
        .assert_json_path("organization.id", organization.id)
        .assert_json_count_at("events", 1)
        .assert_json_count_at("documents", 1)
        .assert_json_missing_path("information_request.requester_id")
        .assert_json_missing_path("information_request.hidden_at")
        .assert_json_missing_path("events.0.created_by_id")
        .assert_json_missing_path("events.0.note")
        .assert_json_missing_path("documents.0.storage_path");

    app.get(format!("/api/v1/public/information-requests/{public_url}"))
        .await
        .assert_ok();

    app.get("/api/v1/information-requests/public/not-a-real-token")
        .await
        .assert_not_found();

    app.get(format!("/api/v1/information-requests/{request_id}"))
        .acting_as(&requester)
        .await
        .assert_ok()
        .assert_json_path("information_request.requester_id", requester.id);

    update!(InformationRequest::query().filter(InformationRequest::id.eq(request_id)) {
        hidden_at: Some(laravel::now().timestamp()),
    })
    .await?;
    app.get(format!("/api/v1/information-requests/public/{public_url}"))
        .await
        .assert_not_found();

    update!(InformationRequest::query().filter(InformationRequest::id.eq(request_id)) {
        hidden_at: None::<laravel::time::Timestamp>,
    })
    .await?;
    app.get(format!("/api/v1/information-requests/public/{public_url}"))
        .await
        .assert_ok();

    app.delete(format!("/api/v1/information-requests/{request_id}/publication"))
        .acting_as(&requester)
        .await
        .assert_ok()
        .assert_json_path("public_url", serde_json::Value::Null);

    app.get(format!("/api/v1/information-requests/public/{public_url}"))
        .await
        .assert_not_found();

    app.delete(format!("/api/v1/information-requests/{request_id}/publication"))
        .acting_as(&requester)
        .await
        .assert_status(409);

    Ok(())
}

#[laravel::test]
async fn invalid_state_transitions_are_rejected_without_losing_events(app: Application) -> laravel::Result<()> {
    let organization = create_organization("State Office").await?;
    let requester = User::factory().create().await?;
    let request_id = create_submitted_request(&app, &requester, organization.id, "Tracked records").await?;

    app.post(format!("/api/v1/information-requests/{request_id}/events"))
        .acting_as(&requester)
        .json(json!({ "kind": "submitted" }))
        .await
        .assert_status(409);

    for kind in [
        "acknowledged",
        "partially_answered",
        "answered",
        "appealed",
        "answered",
        "closed",
    ] {
        app.post(format!("/api/v1/information-requests/{request_id}/events"))
            .acting_as(&requester)
            .json(json!({ "kind": kind, "note": "Tracked transition." }))
            .await
            .assert_created()
            .assert_json_path("kind", kind);
    }

    app.post(format!("/api/v1/information-requests/{request_id}/events"))
        .acting_as(&requester)
        .json(json!({ "kind": "answered" }))
        .await
        .assert_status(409);

    app.post(format!("/api/v1/information-requests/{request_id}/events"))
        .acting_as(&requester)
        .json(json!({
            "kind": "deadline_extended",
            "new_due_at": "2027-02-01T00:00:00Z",
        }))
        .await
        .assert_status(409);

    app.post(format!("/api/v1/information-requests/{request_id}/events"))
        .acting_as(&requester)
        .json(json!({ "kind": "note", "note": "Archived note." }))
        .await
        .assert_created();

    let request = InformationRequest::find_or_fail(request_id).await?;
    assert_eq!(request.status, InformationRequestStatus::Closed);
    assert!(request.answered_at.is_some());
    assert!(request.appealed_at.is_some());

    let events = InformationRequestEvent::query()
        .filter(InformationRequestEvent::information_request_id.eq(request_id))
        .order_by(InformationRequestEvent::occurred_at)
        .order_by(InformationRequestEvent::id)
        .get()
        .await?;
    let kinds: Vec<_> = events.iter().map(|event| event.kind).collect();
    assert_eq!(
        kinds,
        vec![
            InformationRequestEventKind::Submitted,
            InformationRequestEventKind::Acknowledged,
            InformationRequestEventKind::PartiallyAnswered,
            InformationRequestEventKind::Answered,
            InformationRequestEventKind::Appealed,
            InformationRequestEventKind::Answered,
            InformationRequestEventKind::Closed,
            InformationRequestEventKind::Note,
        ]
    );

    let draft = app
        .post("/api/v1/information-requests")
        .acting_as(&requester)
        .json(json!({
            "organization_id": organization.id,
            "subject": "Draft records",
            "request_body": "Draft body.",
            "is_draft": true,
        }))
        .await;
    let draft_id = draft.json()["information_request"]["id"]
        .as_u64()
        .expect("draft request ID");

    app.post(format!("/api/v1/information-requests/{draft_id}/events"))
        .acting_as(&requester)
        .json(json!({ "kind": "answered" }))
        .await
        .assert_status(409);
    assert_eq!(
        InformationRequestEvent::query()
            .filter(InformationRequestEvent::information_request_id.eq(draft_id))
            .count()
            .await?,
        0
    );
    assert_eq!(
        InformationRequest::find_or_fail(draft_id).await?.status,
        InformationRequestStatus::Draft
    );

    app.post(format!("/api/v1/information-requests/{draft_id}/events"))
        .acting_as(&requester)
        .json(json!({ "kind": "submitted" }))
        .await
        .assert_created();
    assert_eq!(
        InformationRequest::find_or_fail(draft_id).await?.status,
        InformationRequestStatus::Submitted
    );

    Ok(())
}
