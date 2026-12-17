use laravel::auth::Authenticated;
use laravel::http::{Created, NoContent};
use laravel::model::{create, update};
use laravel::pagination::Paginator;
use laravel::prelude::*;
use laravel::str::Str;
use laravel::time::Timestamp;
use laravel::validation::{Sometimes, invalid};
use serde_json::{Value, json};

use crate::http::guards::optional_user;
use crate::models::{Analysis, AnalysisClaim, AnalysisPolicy, AnalysisStatus, User, Zone};

#[laravel::query]
pub struct AnalysisFilters {
    pub status: Option<AnalysisStatus>,
    pub zone_id: Option<u64>,
    #[serde(default)]
    pub mine: bool,
    #[serde(default)]
    pub include_hidden: bool,
}

#[laravel::input]
#[validate(authorize(AnalysisPolicy::create))]
pub struct CreateAnalysis {
    #[validate(required, max_length(255))]
    pub title: String,
    #[validate(max_length(255))]
    pub slug: Option<String>,
    #[validate(max_length(2_000))]
    pub summary: Option<String>,
    #[validate(max_length(100_000))]
    pub body: Option<String>,
    pub zone_id: Option<u64>,
}

#[laravel::input(fills = Analysis)]
#[validate(authorize(AnalysisPolicy::update, route("analysis")))]
pub struct UpdateAnalysis {
    #[validate(required, max_length(255))]
    pub title: Sometimes<String>,
    #[validate(max_length(2_000))]
    pub summary: Sometimes<Option<String>>,
    #[validate(max_length(100_000))]
    pub body: Sometimes<Option<String>>,
    pub zone_id: Sometimes<Option<u64>>,
}

pub async fn index(
    Query(filters): Query<AnalysisFilters>,
    request: Request,
) -> laravel::Result<Json<Paginator<Analysis>>> {
    let viewer = optional_user(&request).await?;
    let mut query = Analysis::query().filter(Analysis::deleted_at.is_null());

    let can_moderate = viewer.as_ref().is_some_and(|u| u.role.can_moderate());
    let can_editorial = viewer.as_ref().is_some_and(|u| u.role.can_publish_editorial());

    if !(can_moderate && filters.include_hidden) {
        query = query.filter(Analysis::hidden_at.is_null());
    }

    if filters.mine {
        let Some(ref user) = viewer else {
            laravel::abort!(401, "Unauthenticated.");
        };
        query = query.filter(Analysis::author_id.eq(user.id));
        if let Some(status) = filters.status {
            query = query.filter(Analysis::status.eq(status));
        }
    } else if let Some(status) = filters.status {
        if !matches!(status, AnalysisStatus::Open | AnalysisStatus::Published) && !can_editorial {
            laravel::abort!(
                403,
                "Only editors or administrators may list draft or archived analyses."
            );
        }
        query = query.filter(Analysis::status.eq(status));
    } else if !can_editorial {
        query =
            query.filter(Analysis::status.eq(AnalysisStatus::Open) | Analysis::status.eq(AnalysisStatus::Published));
    }

    if let Some(zone_id) = filters.zone_id {
        query = query.filter(Analysis::zone_id.eq(zone_id));
    }

    let analyses = query
        .order_by(Analysis::published_at.desc())
        .order_by(Analysis::created_at.desc())
        .order_by(Analysis::id.desc())
        .paginate(20)
        .await?
        .with_query_string();

    Ok(Json(analyses))
}

pub async fn show(analysis: Analysis, request: Request) -> laravel::Result<Json<Value>> {
    let viewer = optional_user(&request).await?;
    AnalysisPolicy::view(viewer.as_ref(), &analysis).authorize()?;

    let can_moderate = viewer.is_some_and(|u| u.role.can_moderate());
    let mut claims_query =
        AnalysisClaim::query().filter(AnalysisClaim::analysis_id.eq(analysis.id) & AnalysisClaim::deleted_at.is_null());
    if !can_moderate {
        claims_query = claims_query.filter(AnalysisClaim::hidden_at.is_null());
    }

    let claims = claims_query.order_by(AnalysisClaim::id).get().await?;

    Ok(Json(json!({
        "analysis": analysis,
        "claims": claims,
    })))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<CreateAnalysis>,
) -> laravel::Result<Created<Analysis>> {
    if let Some(zone_id) = form.zone_id {
        ensure_active_zone(zone_id).await?;
    }

    let slug = form.slug.unwrap_or_else(|| form.title.slug());
    if Analysis::query()
        .filter(Analysis::slug.eq(slug.as_str()) & Analysis::deleted_at.is_null())
        .exists()
        .await?
    {
        invalid!(slug => "The analysis slug has already been taken.");
    }

    let analysis = create!(Analysis {
        author_id: user.id,
        zone_id: form.zone_id,
        title: &form.title,
        slug: &slug,
        summary: &form.summary,
        body: &form.body,
        status: AnalysisStatus::Draft,
        published_at: None::<Timestamp>,
        hidden_at: None::<Timestamp>,
    })
    .await?;

    Ok(Created(analysis))
}

pub async fn update(
    Authenticated(_user): Authenticated<User>,
    mut analysis: Analysis,
    Valid(form): Valid<UpdateAnalysis>,
) -> laravel::Result<Json<Analysis>> {
    if let Sometimes::Present(Some(zone_id)) = form.zone_id {
        ensure_active_zone(zone_id).await?;
    }

    update!(analysis { ..form }).await?;

    Ok(Json(analysis))
}

pub async fn destroy(Authenticated(user): Authenticated<User>, mut analysis: Analysis) -> laravel::Result<NoContent> {
    user.authorize(AnalysisPolicy::delete, &analysis).await?;

    update!(analysis {
        deleted_at: Some(laravel::now().timestamp()),
    })
    .await?;

    Ok(NoContent)
}

async fn ensure_active_zone(zone_id: u64) -> laravel::Result<()> {
    let exists = Zone::query()
        .filter(Zone::id.eq(zone_id) & Zone::deleted_at.is_null())
        .exists()
        .await?;

    if !exists {
        invalid!(zone_id => "The selected zone is invalid.");
    }

    Ok(())
}
