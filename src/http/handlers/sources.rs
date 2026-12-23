use laravel::auth::Authenticated;
use laravel::http::Created;
use laravel::model::create;
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::models::{Source, SourceKind, User};

#[laravel::input]
#[validate(authenticated)]
pub struct CreateSource {
    #[validate(required, max_length(255))]
    pub title: String,
    #[validate(max_length(255))]
    pub publisher: Option<String>,
    #[validate(url, max_length(500))]
    pub url: Option<String>,
    #[validate(url, max_length(500))]
    pub archived_url: Option<String>,
    #[validate(required)]
    pub kind: SourceKind,
    #[validate(max_length(5_000))]
    pub description: Option<String>,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<CreateSource>,
) -> laravel::Result<Created<Source>> {
    laravel::abort_if(!user.role.can_author_content(), 403)?;

    if form.url.is_none() && form.archived_url.is_none() {
        invalid!(url => "A source must include a URL or an archived URL.");
    }

    let source = create!(Source {
        created_by_id: user.id,
        organization_id: None::<u64>,
        title: &form.title,
        publisher: &form.publisher,
        url: &form.url,
        archived_url: &form.archived_url,
        storage_path: None::<&str>,
        kind: form.kind,
        description: &form.description,
        published_at: None::<laravel::time::Timestamp>,
        retrieved_at: None::<laravel::time::Timestamp>,
    })
    .await?;

    Ok(Created(source))
}
