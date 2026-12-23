use laravel::auth::Authenticated;
use laravel::db;
use laravel::http::Created;
use laravel::model::create;
use laravel::prelude::*;
use laravel::time::Timestamp;

use crate::models::{
    InformationRequest, InformationRequestDocument, InformationRequestDocumentKind, InformationRequestPolicy, User,
};

#[laravel::input]
#[validate(authorize(InformationRequestPolicy::register_document, route("information_request")))]
pub struct CreateInformationRequestDocument {
    #[validate(required, max_length(255))]
    pub title: String,
    #[validate(required, max_length(500))]
    pub storage_path: String,
    #[validate(max_length(255))]
    pub mime_type: Option<String>,
    #[validate(min_value(0))]
    pub size_bytes: Option<i64>,
    pub received_at: Option<Timestamp>,
    #[serde(default = "default_document_kind")]
    pub kind: InformationRequestDocumentKind,
}

fn default_document_kind() -> InformationRequestDocumentKind {
    InformationRequestDocumentKind::Other
}

pub async fn index(
    Authenticated(user): Authenticated<User>,
    information_request: InformationRequest,
) -> laravel::Result<Json<Vec<InformationRequestDocument>>> {
    user.authorize(InformationRequestPolicy::view, &information_request)
        .await?;

    let documents = InformationRequestDocument::query()
        .filter(InformationRequestDocument::information_request_id.eq(information_request.id))
        .order_by(InformationRequestDocument::created_at)
        .order_by(InformationRequestDocument::id)
        .get()
        .await?;

    Ok(Json(documents))
}

pub async fn show(
    Authenticated(user): Authenticated<User>,
    information_request: InformationRequest,
    information_request_document: InformationRequestDocument,
) -> laravel::Result<Json<InformationRequestDocument>> {
    user.authorize(InformationRequestPolicy::view, &information_request)
        .await?;
    laravel::abort_if(
        information_request_document.information_request_id != information_request.id,
        404,
    )?;

    Ok(Json(information_request_document))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    information_request: InformationRequest,
    Valid(form): Valid<CreateInformationRequestDocument>,
) -> laravel::Result<Created<InformationRequestDocument>> {
    let document = db::transaction(async |_| {
        let current_request = InformationRequest::query()
            .filter(InformationRequest::id.eq(information_request.id) & InformationRequest::deleted_at.is_null())
            .lock_for_update()
            .first_or_fail()
            .await?;
        user.authorize(InformationRequestPolicy::register_document, &current_request)
            .await?;

        let document = create!(InformationRequestDocument {
            information_request_id: current_request.id,
            title: &form.title,
            storage_path: &form.storage_path,
            mime_type: &form.mime_type,
            size_bytes: form.size_bytes,
            received_at: form.received_at,
            kind: form.kind,
        })
        .await?;

        Ok(document)
    })
    .await?;

    Ok(Created(document))
}
