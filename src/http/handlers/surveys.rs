use laravel::auth::Authenticated;
use laravel::db;
use laravel::http::{Created, NoContent};
use laravel::model::{create, update};
use laravel::pagination::Paginator;
use laravel::prelude::*;
use laravel::str::Str;
use laravel::time::Timestamp;
use laravel::validation::{Sometimes, invalid};
use serde_json::{Value, json};

use crate::http::guards::optional_user;
use crate::models::{
    Survey, SurveyPolicy, SurveyQuestion, SurveyResponseMode, SurveyResultsVisibility, SurveyStatus, SurveySubmission,
    User, Zone,
};
use crate::support::conflict;

#[laravel::query]
pub struct SurveyFilters {
    pub status: Option<SurveyStatus>,
    pub zone_id: Option<u64>,
    #[serde(default)]
    pub mine: bool,
    #[serde(default)]
    pub include_hidden: bool,
}

#[laravel::input]
#[validate(authorize(SurveyPolicy::create))]
pub struct CreateSurvey {
    #[validate(required, max_length(255))]
    pub title: String,
    #[validate(max_length(255))]
    pub slug: Option<String>,
    #[validate(max_length(10_000))]
    pub description: Option<String>,
    pub zone_id: Option<u64>,
    #[serde(default = "default_response_mode")]
    pub response_mode: SurveyResponseMode,
    #[serde(default = "default_results_visibility")]
    pub results_visibility: SurveyResultsVisibility,
    pub starts_at: Option<Timestamp>,
    pub ends_at: Option<Timestamp>,
}

fn default_response_mode() -> SurveyResponseMode {
    SurveyResponseMode::Anonymous
}

fn default_results_visibility() -> SurveyResultsVisibility {
    SurveyResultsVisibility::AfterClose
}

#[laravel::input(fills = Survey)]
#[validate(authorize(SurveyPolicy::update, route("survey")))]
pub struct UpdateSurvey {
    #[validate(required, max_length(255))]
    pub title: Sometimes<String>,
    #[validate(max_length(10_000))]
    pub description: Sometimes<Option<String>>,
    pub zone_id: Sometimes<Option<u64>>,
    pub response_mode: Sometimes<SurveyResponseMode>,
    pub results_visibility: Sometimes<SurveyResultsVisibility>,
    pub starts_at: Sometimes<Option<Timestamp>>,
    pub ends_at: Sometimes<Option<Timestamp>>,
}

pub async fn index(Query(filters): Query<SurveyFilters>, request: Request) -> laravel::Result<Json<Paginator<Survey>>> {
    let viewer = optional_user(&request).await?;
    let mut query = Survey::query().filter(Survey::deleted_at.is_null());

    let can_moderate = viewer.as_ref().is_some_and(|u| u.role.can_moderate());
    let can_editorial = viewer.as_ref().is_some_and(|u| u.role.can_publish_editorial());

    if !(can_moderate && filters.include_hidden) {
        query = query.filter(Survey::hidden_at.is_null());
    }

    if filters.mine {
        let Some(ref user) = viewer else {
            laravel::abort!(401, "Unauthenticated.");
        };
        query = query.filter(Survey::creator_id.eq(user.id));
        if let Some(status) = filters.status {
            query = query.filter(Survey::status.eq(status));
        }
    } else if let Some(status) = filters.status {
        if !matches!(status, SurveyStatus::Open | SurveyStatus::Closed) && !can_editorial {
            laravel::abort!(
                403,
                "Only editors or administrators may list draft or archived surveys."
            );
        }
        query = query.filter(Survey::status.eq(status));
    } else if !can_editorial {
        query = query.filter(Survey::status.eq(SurveyStatus::Open) | Survey::status.eq(SurveyStatus::Closed));
    }

    if let Some(zone_id) = filters.zone_id {
        query = query.filter(Survey::zone_id.eq(zone_id));
    }

    let surveys = query
        .order_by(Survey::created_at.desc())
        .order_by(Survey::id.desc())
        .paginate(20)
        .await?
        .with_query_string();

    Ok(Json(surveys))
}

pub async fn show(survey: Survey, request: Request) -> laravel::Result<Json<Value>> {
    let viewer = optional_user(&request).await?;
    SurveyPolicy::view(viewer.as_ref(), &survey).authorize()?;

    let questions = SurveyQuestion::query()
        .filter(SurveyQuestion::survey_id.eq(survey.id))
        .with(SurveyQuestion::options)
        .order_by(SurveyQuestion::position)
        .order_by(SurveyQuestion::id)
        .get()
        .await?;

    Ok(Json(json!({
        "survey": survey,
        "questions": questions,
    })))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<CreateSurvey>,
) -> laravel::Result<Created<Survey>> {
    if let Some(zone_id) = form.zone_id {
        ensure_active_zone(zone_id).await?;
    }
    if let (Some(starts), Some(ends)) = (form.starts_at, form.ends_at)
        && ends <= starts
    {
        invalid!(ends_at => "The end time must be after the start time.");
    }

    let slug = form.slug.unwrap_or_else(|| form.title.slug());
    if Survey::query()
        .filter(Survey::slug.eq(slug.as_str()) & Survey::deleted_at.is_null())
        .exists()
        .await?
    {
        invalid!(slug => "The survey slug has already been taken.");
    }

    let survey = create!(Survey {
        creator_id: user.id,
        zone_id: form.zone_id,
        title: &form.title,
        slug: &slug,
        description: &form.description,
        status: SurveyStatus::Draft,
        response_mode: form.response_mode,
        results_visibility: form.results_visibility,
        starts_at: form.starts_at,
        ends_at: form.ends_at,
        hidden_at: None::<Timestamp>,
    })
    .await?;

    Ok(Created(survey))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    survey: Survey,
    Valid(form): Valid<UpdateSurvey>,
) -> laravel::Result<Json<Survey>> {
    if let Sometimes::Present(Some(zone_id)) = form.zone_id {
        ensure_active_zone(zone_id).await?;
    }

    let survey_id = survey.id;
    let survey = db::transaction(async |_| {
        let mut survey = Survey::query()
            .filter(Survey::id.eq(survey_id))
            .lock_for_update()
            .first_or_fail()
            .await?;
        SurveyPolicy::update(&user, &survey).authorize()?;

        let has_submissions = SurveySubmission::query()
            .filter(SurveySubmission::survey_id.eq(survey.id))
            .exists()
            .await?;

        if let Sometimes::Present(new_mode) = form.response_mode
            && new_mode != survey.response_mode
            && has_submissions
        {
            return Err(conflict(
                "Cannot change survey response_mode after submissions have been recorded.",
            ));
        }

        if let Sometimes::Present(new_visibility) = form.results_visibility
            && new_visibility != survey.results_visibility
            && has_submissions
        {
            return Err(conflict(
                "Cannot change survey results_visibility after submissions have been recorded.",
            ));
        }

        let starts_at = match form.starts_at {
            Sometimes::Present(val) => val,
            Sometimes::Missing => survey.starts_at,
        };
        let ends_at = match form.ends_at {
            Sometimes::Present(val) => val,
            Sometimes::Missing => survey.ends_at,
        };
        if let (Some(starts), Some(ends)) = (starts_at, ends_at)
            && ends <= starts
        {
            invalid!(ends_at => "The end time must be after the start time.");
        }

        update!(survey { ..form }).await?;
        Ok(survey)
    })
    .await?;

    Ok(Json(survey))
}

pub async fn destroy(Authenticated(user): Authenticated<User>, mut survey: Survey) -> laravel::Result<NoContent> {
    user.authorize(SurveyPolicy::delete, &survey).await?;

    update!(survey {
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
