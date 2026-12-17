use laravel::auth::Authenticated;
use laravel::db;
use laravel::http::{Created, NoContent};
use laravel::model::{create, update};
use laravel::pagination::Paginator;
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::validation::{Sometimes, invalid};
use serde_json::{Value, json};

use crate::models::{
    InformationRequest, InformationRequestEvent, InformationRequestEventKind, InformationRequestPolicy,
    InformationRequestStatus, Organization, User,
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

    let organization = Organization::query()
        .filter(Organization::id.eq(information_request.organization_id) & Organization::deleted_at.is_null())
        .first_or_fail()
        .await?;
    let events = InformationRequestEvent::query()
        .filter(InformationRequestEvent::information_request_id.eq(information_request.id))
        .order_by(InformationRequestEvent::occurred_at)
        .order_by(InformationRequestEvent::id)
        .get()
        .await?;

    Ok(Json(json!({
        "information_request": information_request,
        "organization": organization,
        "events": events,
    })))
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
