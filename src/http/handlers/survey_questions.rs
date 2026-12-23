use laravel::auth::Authenticated;
use laravel::db;
use laravel::http::{Created, NoContent};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::{Sometimes, invalid};
use serde::Serialize;
use serde_json::{Value, json};

use crate::models::{Survey, SurveyOption, SurveyPolicy, SurveyQuestion, SurveyQuestionType, SurveySubmission, User};
use crate::support::conflict;

#[laravel::input]
#[derive(Debug, Clone, Serialize)]
pub struct OptionInput {
    #[validate(required, max_length(255))]
    pub label: String,
    #[validate(max_length(255))]
    pub value: Option<String>,
    #[serde(default)]
    pub position: i32,
}

#[laravel::input]
#[validate(authorize(SurveyPolicy::update, route("survey")))]
pub struct CreateSurveyQuestion {
    #[validate(required, max_length(2_000))]
    pub prompt: String,
    #[validate(max_length(2_000))]
    pub help_text: Option<String>,
    #[validate(required)]
    pub question_type: SurveyQuestionType,
    #[serde(default)]
    pub required: bool,
    #[serde(default)]
    pub position: i32,
    pub scale_min: Option<i32>,
    pub scale_max: Option<i32>,
    #[serde(default)]
    pub options: Vec<OptionInput>,
}

#[laravel::input(fills = SurveyQuestion)]
#[validate(authorize(SurveyPolicy::update, route("survey")))]
pub struct UpdateSurveyQuestion {
    #[validate(required, max_length(2_000))]
    pub prompt: Sometimes<String>,
    #[validate(max_length(2_000))]
    pub help_text: Sometimes<Option<String>>,
    pub required: Sometimes<bool>,
    pub position: Sometimes<i32>,
    pub scale_min: Sometimes<Option<i32>>,
    pub scale_max: Sometimes<Option<i32>>,
}

pub async fn store(
    Authenticated(_user): Authenticated<User>,
    survey: Survey,
    Valid(form): Valid<CreateSurveyQuestion>,
) -> laravel::Result<Created<Value>> {
    if matches!(
        form.question_type,
        SurveyQuestionType::SingleChoice | SurveyQuestionType::MultipleChoice
    ) && form.options.is_empty()
    {
        invalid!(options => "Choice questions require at least one option.");
    }
    if form.options.iter().any(|opt| opt.label.trim().is_empty()) {
        invalid!(options => "Each option requires a non-empty label.");
    }
    if let (Some(min), Some(max)) = (form.scale_min, form.scale_max)
        && max <= min
    {
        invalid!(scale_max => "scale_max must be greater than scale_min.");
    }

    let (question, options) = db::transaction(async |_| {
        lock_survey(survey.id).await?;
        ensure_no_submissions(survey.id).await?;
        let question = create!(SurveyQuestion {
            survey_id: survey.id,
            prompt: &form.prompt,
            help_text: &form.help_text,
            question_type: form.question_type,
            required: form.required,
            position: form.position,
            scale_min: form.scale_min,
            scale_max: form.scale_max,
        })
        .await?;

        let mut created_options = Vec::with_capacity(form.options.len());
        for (idx, opt) in form.options.iter().enumerate() {
            let pos = if opt.position == 0 { idx as i32 } else { opt.position };
            let option = create!(SurveyOption {
                question_id: question.id,
                label: opt.label.trim(),
                value: &opt.value,
                position: pos,
            })
            .await?;
            created_options.push(option);
        }

        Ok((question, created_options))
    })
    .await?;

    Ok(Created(json!({
        "question": question,
        "options": options,
    })))
}

pub async fn update(
    Authenticated(_user): Authenticated<User>,
    survey: Survey,
    survey_question: SurveyQuestion,
    Valid(form): Valid<UpdateSurveyQuestion>,
) -> laravel::Result<Json<SurveyQuestion>> {
    laravel::abort_if(survey_question.survey_id != survey.id, 404)?;

    let survey_question = db::transaction(async |_| {
        lock_survey(survey.id).await?;
        ensure_no_submissions(survey.id).await?;
        let mut survey_question = survey_question;
        update!(survey_question { ..form }).await?;
        Ok(survey_question)
    })
    .await?;

    Ok(Json(survey_question))
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    survey: Survey,
    survey_question: SurveyQuestion,
) -> laravel::Result<NoContent> {
    user.authorize(SurveyPolicy::update, &survey).await?;
    laravel::abort_if(survey_question.survey_id != survey.id, 404)?;

    db::transaction(async |_| {
        lock_survey(survey.id).await?;
        ensure_no_submissions(survey.id).await?;
        survey_question.delete().await?;
        Ok(())
    })
    .await?;

    Ok(NoContent)
}

async fn lock_survey(survey_id: u64) -> laravel::Result<()> {
    Survey::query()
        .filter(Survey::id.eq(survey_id))
        .lock_for_update()
        .first_or_fail()
        .await?;
    Ok(())
}

async fn ensure_no_submissions(survey_id: u64) -> laravel::Result<()> {
    let has_submissions = SurveySubmission::query()
        .filter(SurveySubmission::survey_id.eq(survey_id))
        .exists()
        .await?;

    if has_submissions {
        return Err(conflict(
            "Cannot modify survey questions or options after the first response has been submitted.",
        ));
    }

    Ok(())
}
