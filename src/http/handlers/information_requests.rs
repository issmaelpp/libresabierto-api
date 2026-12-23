use laravel::auth::Authenticated;
use laravel::db;
use laravel::http::{Created, NoContent};
use laravel::model::{create, update};
use laravel::pagination::Paginator;
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::validation::{Sometimes, invalid};
use serde::Serialize;
use serde_json::{Value, json};

use crate::models::{
    InformationRequest, InformationRequestDocument, InformationRequestDocumentKind, InformationRequestEvent,
    InformationRequestEventKind, InformationRequestPolicy, InformationRequestStatus, Organization, OrganizationKind,
    User,
};
use crate::support::conflict;

#[laravel::input]
#[validate(authorize(InformationRequestPolicy::create))]
pub struct CreateInformationRequest {
    #[validate(required)]
    organization_id: u64,
    #[validate(required, max_length(255))]
    subject: String,
    #[validate(required, max_length(20_000))]
    request_body: String,
    #[validate(max_length(500))]
    legal_basis: Option<String>,
    #[serde(default)]
    is_draft: bool,
}

#[laravel::input(fills = InformationRequest)]
#[validate(authorize(InformationRequestPolicy::update, route("information_request")))]
pub struct UpdateInformationRequest {
    pub organization_id: Sometimes<u64>,
    #[validate(required, max_length(255))]
    pub subject: Sometimes<String>,
    #[validate(required, max_length(20_000))]
    pub request_body: Sometimes<String>,
    #[validate(max_length(500))]
    pub legal_basis: Sometimes<Option<String>>,
}

#[laravel::input]
#[validate(authorize(InformationRequestPolicy::register_event, route("information_request")))]
pub struct CreateInformationRequestEvent {
    #[validate(required)]
    kind: InformationRequestEventKind,
    #[validate(required_if(kind, "note"), max_length(10_000))]
    note: Option<String>,
    #[validate(required_if(kind, "deadline_extended"))]
    new_due_at: Option<Timestamp>,
}

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Json<Paginator<InformationRequest>>> {
    user.authorize(InformationRequestPolicy::view_any, ()).await?;

    let mut query = InformationRequest::query()
        .filter(InformationRequest::requester_id.eq(user.id) & InformationRequest::deleted_at.is_null());

    if !user.role.can_moderate() {
        query = query.filter(InformationRequest::hidden_at.is_null());
    }

    let requests = query
        .order_by(InformationRequest::created_at.desc())
        .order_by(InformationRequest::id.desc())
        .paginate(20)
        .await?;

    Ok(Json(requests))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<CreateInformationRequest>,
) -> laravel::Result<Created<Value>> {
    ensure_active_organization(form.organization_id).await?;

    let now = laravel::now().timestamp();
    let initial_status = if form.is_draft {
        InformationRequestStatus::Draft
    } else {
        InformationRequestStatus::Submitted
    };
    let submitted_at = (!form.is_draft).then_some(now);

    let (information_request, event) = db::transaction(async |_| {
        let information_request = create!(InformationRequest {
            requester_id: user.id,
            organization_id: form.organization_id,
            reference_code: None::<String>,
            subject: &form.subject,
            request_body: &form.request_body,
            legal_basis: &form.legal_basis,
            status: initial_status,
            submitted_at,
            due_at: None::<Timestamp>,
            answered_at: None::<Timestamp>,
            appealed_at: None::<Timestamp>,
            public_url: None::<String>,
            hidden_at: None::<Timestamp>,
        })
        .await?;

        let event = if form.is_draft {
            None
        } else {
            Some(
                create!(InformationRequestEvent {
                    information_request_id: information_request.id,
                    created_by_id: user.id,
                    kind: InformationRequestEventKind::Submitted,
                    occurred_at: now,
                    new_due_at: None::<Timestamp>,
                    note: None::<String>,
                })
                .await?,
            )
        };

        Ok((information_request, event))
    })
    .await?;

    Ok(Created(json!({
        "information_request": information_request,
        "event": event,
    })))
}

pub async fn show(
    Authenticated(user): Authenticated<User>,
    information_request: InformationRequest,
) -> laravel::Result<Json<Value>> {
    user.authorize(InformationRequestPolicy::view, &information_request)
        .await?;

    let organization = active_organization(information_request.organization_id).await?;
    let events = request_events(information_request.id).await?;
    let documents = request_documents(information_request.id).await?;

    Ok(Json(json!({
        "information_request": information_request,
        "organization": organization,
        "events": events,
        "documents": documents,
    })))
}

pub async fn show_public(Params(public_url): Params<String>) -> laravel::Result<Json<Value>> {
    let information_request = InformationRequest::query()
        .filter(
            InformationRequest::public_url.eq(public_url.as_str())
                & InformationRequest::deleted_at.is_null()
                & InformationRequest::hidden_at.is_null(),
        )
        .first_or_fail()
        .await?;
    if information_request.status == InformationRequestStatus::Draft {
        laravel::abort!(404);
    }

    let organization = active_organization(information_request.organization_id).await?;
    let events = request_events(information_request.id).await?;
    let documents = request_documents(information_request.id).await?;

    let public_request = PublicInformationRequest::from(information_request);
    let public_organization = PublicOrganization::from(organization);
    let public_events: Vec<_> = events.into_iter().map(PublicInformationRequestEvent::from).collect();
    let public_documents: Vec<_> = documents
        .into_iter()
        .map(PublicInformationRequestDocument::from)
        .collect();

    Ok(Json(json!({
        "information_request": public_request,
        "organization": public_organization,
        "events": public_events,
        "documents": public_documents,
    })))
}

#[derive(Serialize)]
pub struct PublicInformationRequest {
    pub id: u64,
    pub reference_code: Option<String>,
    pub subject: String,
    pub request_body: String,
    pub legal_basis: Option<String>,
    pub status: InformationRequestStatus,
    pub submitted_at: Option<Timestamp>,
    pub due_at: Option<Timestamp>,
    pub answered_at: Option<Timestamp>,
    pub appealed_at: Option<Timestamp>,
    pub public_url: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl From<InformationRequest> for PublicInformationRequest {
    fn from(request: InformationRequest) -> Self {
        Self {
            id: request.id,
            reference_code: request.reference_code,
            subject: request.subject,
            request_body: request.request_body,
            legal_basis: request.legal_basis,
            status: request.status,
            submitted_at: request.submitted_at,
            due_at: request.due_at,
            answered_at: request.answered_at,
            appealed_at: request.appealed_at,
            public_url: request.public_url,
            created_at: request.created_at,
            updated_at: request.updated_at,
        }
    }
}

#[derive(Serialize)]
pub struct PublicInformationRequestEvent {
    pub id: u64,
    pub information_request_id: u64,
    pub kind: InformationRequestEventKind,
    pub occurred_at: Timestamp,
    pub new_due_at: Option<Timestamp>,
}

impl From<InformationRequestEvent> for PublicInformationRequestEvent {
    fn from(event: InformationRequestEvent) -> Self {
        Self {
            id: event.id,
            information_request_id: event.information_request_id,
            kind: event.kind,
            occurred_at: event.occurred_at,
            new_due_at: event.new_due_at,
        }
    }
}

#[derive(Serialize)]
pub struct PublicInformationRequestDocument {
    pub id: u64,
    pub information_request_id: u64,
    pub title: String,
    pub mime_type: Option<String>,
    pub size_bytes: Option<i64>,
    pub received_at: Option<Timestamp>,
    pub kind: InformationRequestDocumentKind,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl From<InformationRequestDocument> for PublicInformationRequestDocument {
    fn from(document: InformationRequestDocument) -> Self {
        Self {
            id: document.id,
            information_request_id: document.information_request_id,
            title: document.title,
            mime_type: document.mime_type,
            size_bytes: document.size_bytes,
            received_at: document.received_at,
            kind: document.kind,
            created_at: document.created_at,
            updated_at: document.updated_at,
        }
    }
}

#[derive(Serialize)]
pub struct PublicOrganization {
    pub id: u64,
    pub name: String,
    pub slug: String,
    pub kind: OrganizationKind,
    pub parent_id: Option<u64>,
    pub website: Option<String>,
    pub description: Option<String>,
}

impl From<Organization> for PublicOrganization {
    fn from(organization: Organization) -> Self {
        Self {
            id: organization.id,
            name: organization.name,
            slug: organization.slug,
            kind: organization.kind,
            parent_id: organization.parent_id,
            website: organization.website,
            description: organization.description,
        }
    }
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    information_request: InformationRequest,
    Valid(form): Valid<UpdateInformationRequest>,
) -> laravel::Result<Json<InformationRequest>> {
    if let Sometimes::Present(org_id) = form.organization_id {
        ensure_active_organization(org_id).await?;
    }

    let updated = db::transaction(async |_| {
        let mut current_request = InformationRequest::query()
            .filter(InformationRequest::id.eq(information_request.id) & InformationRequest::deleted_at.is_null())
            .lock_for_update()
            .first_or_fail()
            .await?;
        user.authorize(InformationRequestPolicy::update, &current_request)
            .await?;

        if current_request.status != InformationRequestStatus::Draft {
            return Err(conflict("Only draft information requests can be edited."));
        }

        update!(current_request { ..form }).await?;

        Ok(current_request)
    })
    .await?;

    Ok(Json(updated))
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    information_request: InformationRequest,
) -> laravel::Result<NoContent> {
    user.authorize(InformationRequestPolicy::delete, &information_request)
        .await?;

    db::transaction(async |_| {
        let mut current_request = InformationRequest::query()
            .filter(InformationRequest::id.eq(information_request.id) & InformationRequest::deleted_at.is_null())
            .lock_for_update()
            .first_or_fail()
            .await?;
        user.authorize(InformationRequestPolicy::delete, &current_request)
            .await?;

        if current_request.status != InformationRequestStatus::Draft {
            return Err(conflict("Only draft information requests can be deleted."));
        }

        update!(current_request {
            deleted_at: Some(laravel::now().timestamp()),
        })
        .await?;

        Ok(())
    })
    .await?;

    Ok(NoContent)
}

pub async fn store_event(
    Authenticated(user): Authenticated<User>,
    information_request: InformationRequest,
    Valid(form): Valid<CreateInformationRequestEvent>,
) -> laravel::Result<Created<InformationRequestEvent>> {
    if form.kind != InformationRequestEventKind::DeadlineExtended && form.new_due_at.is_some() {
        invalid!(new_due_at => "The new due date is only allowed for a deadline extension.");
    }

    let event = db::transaction(async |_| {
        let mut current_request = InformationRequest::query()
            .filter(InformationRequest::id.eq(information_request.id) & InformationRequest::deleted_at.is_null())
            .lock_for_update()
            .first_or_fail()
            .await?;
        user.authorize(InformationRequestPolicy::register_event, &current_request)
            .await?;
        ensure_valid_transition(current_request.status, form.kind)?;
        let occurred_at = laravel::now().timestamp();

        let event = create!(InformationRequestEvent {
            information_request_id: current_request.id,
            created_by_id: user.id,
            kind: form.kind,
            occurred_at,
            new_due_at: form.new_due_at,
            note: &form.note,
        })
        .await?;

        project_event(&mut current_request, form.kind, occurred_at, form.new_due_at).await?;

        Ok(event)
    })
    .await?;

    Ok(Created(event))
}

async fn ensure_active_organization(organization_id: u64) -> laravel::Result<()> {
    let exists = Organization::query()
        .filter(Organization::id.eq(organization_id) & Organization::deleted_at.is_null())
        .exists()
        .await?;

    if !exists {
        invalid!(organization_id => "The selected organization is invalid.");
    }

    Ok(())
}

async fn active_organization(organization_id: u64) -> laravel::Result<Organization> {
    Organization::query()
        .filter(Organization::id.eq(organization_id) & Organization::deleted_at.is_null())
        .first_or_fail()
        .await
}

async fn request_events(information_request_id: u64) -> laravel::Result<Vec<InformationRequestEvent>> {
    InformationRequestEvent::query()
        .filter(InformationRequestEvent::information_request_id.eq(information_request_id))
        .order_by(InformationRequestEvent::occurred_at)
        .order_by(InformationRequestEvent::id)
        .get()
        .await
}

async fn request_documents(information_request_id: u64) -> laravel::Result<Vec<InformationRequestDocument>> {
    InformationRequestDocument::query()
        .filter(InformationRequestDocument::information_request_id.eq(information_request_id))
        .order_by(InformationRequestDocument::created_at)
        .order_by(InformationRequestDocument::id)
        .get()
        .await
}

fn ensure_valid_transition(
    current: InformationRequestStatus,
    kind: InformationRequestEventKind,
) -> laravel::Result<()> {
    use InformationRequestEventKind as Event;
    use InformationRequestStatus as Status;

    let allowed = match kind {
        Event::Note => true,
        Event::DeadlineExtended => !matches!(current, Status::Draft | Status::Closed),
        Event::Submitted => current == Status::Draft,
        Event::Acknowledged => current == Status::Submitted,
        Event::PartiallyAnswered => matches!(
            current,
            Status::Submitted | Status::Acknowledged | Status::PartiallyAnswered
        ),
        Event::Answered | Event::Rejected => matches!(
            current,
            Status::Submitted | Status::Acknowledged | Status::PartiallyAnswered | Status::Appealed
        ),
        Event::NoResponse => matches!(
            current,
            Status::Submitted | Status::Acknowledged | Status::PartiallyAnswered
        ),
        Event::Appealed => matches!(
            current,
            Status::PartiallyAnswered | Status::Answered | Status::Rejected | Status::NoResponse
        ),
        Event::Closed => matches!(
            current,
            Status::Submitted
                | Status::Acknowledged
                | Status::PartiallyAnswered
                | Status::Answered
                | Status::Rejected
                | Status::NoResponse
                | Status::Appealed
        ),
    };

    if allowed {
        Ok(())
    } else {
        Err(conflict(format!(
            "Cannot record `{kind:?}` event for an information request in `{current:?}` status."
        )))
    }
}

async fn project_event(
    information_request: &mut InformationRequest,
    kind: InformationRequestEventKind,
    occurred_at: Timestamp,
    new_due_at: Option<Timestamp>,
) -> laravel::Result<()> {
    match kind {
        InformationRequestEventKind::Submitted => {
            update!(information_request {
                status: InformationRequestStatus::Submitted,
                submitted_at: Some(occurred_at)
            })
            .await?;
        }
        InformationRequestEventKind::Acknowledged => {
            update!(information_request {
                status: InformationRequestStatus::Acknowledged
            })
            .await?;
        }
        InformationRequestEventKind::PartiallyAnswered => {
            update!(information_request {
                status: InformationRequestStatus::PartiallyAnswered,
                answered_at: Some(occurred_at)
            })
            .await?;
        }
        InformationRequestEventKind::Answered => {
            update!(information_request {
                status: InformationRequestStatus::Answered,
                answered_at: Some(occurred_at)
            })
            .await?;
        }
        InformationRequestEventKind::Rejected => {
            update!(information_request {
                status: InformationRequestStatus::Rejected,
                answered_at: Some(occurred_at)
            })
            .await?;
        }
        InformationRequestEventKind::NoResponse => {
            update!(information_request {
                status: InformationRequestStatus::NoResponse
            })
            .await?;
        }
        InformationRequestEventKind::DeadlineExtended => {
            update!(information_request { due_at: new_due_at }).await?;
        }
        InformationRequestEventKind::Appealed => {
            update!(information_request {
                status: InformationRequestStatus::Appealed,
                appealed_at: Some(occurred_at)
            })
            .await?;
        }
        InformationRequestEventKind::Closed => {
            update!(information_request {
                status: InformationRequestStatus::Closed
            })
            .await?;
        }
        InformationRequestEventKind::Note => {}
    }

    Ok(())
}
