use laravel::auth::Authenticated;
use laravel::db;
use laravel::model::update;
use laravel::prelude::*;

use crate::models::{Survey, SurveyPolicy, SurveyQuestion, SurveyStatus, User};
use crate::support::conflict;

pub async fn open(Authenticated(user): Authenticated<User>, survey: Survey) -> laravel::Result<Json<Survey>> {
    user.authorize(SurveyPolicy::publish, &survey).await?;
    let survey_id = survey.id;

    let survey = db::transaction(async |_| {
        let mut survey = Survey::query()
            .filter(Survey::id.eq(survey_id))
            .lock_for_update()
            .first_or_fail()
            .await?;

        if survey.status == SurveyStatus::Open {
            return Err(conflict("This survey is already open."));
        }
        if survey.status == SurveyStatus::Archived {
            return Err(conflict("An archived survey cannot be reopened."));
        }

        let has_questions = SurveyQuestion::query()
            .filter(SurveyQuestion::survey_id.eq(survey.id))
            .exists()
            .await?;
        if !has_questions {
            return Err(conflict("Cannot open a survey without at least one question."));
        }

        update!(survey {
            status: SurveyStatus::Open,
        })
        .await?;
        Ok(survey)
    })
    .await?;

    Ok(Json(survey))
}

pub async fn close(Authenticated(user): Authenticated<User>, survey: Survey) -> laravel::Result<Json<Survey>> {
    user.authorize(SurveyPolicy::publish, &survey).await?;
    let survey_id = survey.id;

    let survey = db::transaction(async |_| {
        let mut survey = Survey::query()
            .filter(Survey::id.eq(survey_id))
            .lock_for_update()
            .first_or_fail()
            .await?;

        if survey.status == SurveyStatus::Closed {
            return Err(conflict("This survey is already closed."));
        }
        if survey.status != SurveyStatus::Open {
            return Err(conflict("Only an open survey can be closed."));
        }

        update!(survey {
            status: SurveyStatus::Closed,
        })
        .await?;
        Ok(survey)
    })
    .await?;

    Ok(Json(survey))
}

pub async fn archive(Authenticated(user): Authenticated<User>, survey: Survey) -> laravel::Result<Json<Survey>> {
    user.authorize(SurveyPolicy::publish, &survey).await?;
    let survey_id = survey.id;

    let survey = db::transaction(async |_| {
        let mut survey = Survey::query()
            .filter(Survey::id.eq(survey_id))
            .lock_for_update()
            .first_or_fail()
            .await?;

        if survey.status == SurveyStatus::Archived {
            return Err(conflict("This survey is already archived."));
        }

        update!(survey {
            status: SurveyStatus::Archived,
        })
        .await?;
        Ok(survey)
    })
    .await?;

    Ok(Json(survey))
}
