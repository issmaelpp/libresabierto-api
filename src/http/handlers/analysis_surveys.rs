use laravel::auth::Authenticated;
use laravel::http::{Created, NoContent};
use laravel::model::create;
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::validation::invalid;

use crate::models::{Analysis, AnalysisPolicy, AnalysisSurvey, Survey, SurveyPolicy, User};
use crate::support::conflict;

#[laravel::input]
#[validate(authorize(AnalysisPolicy::update, route("analysis")))]
pub struct CreateAnalysisSurvey {
    #[validate(required)]
    pub survey_id: u64,
    #[validate(required)]
    pub data_cutoff_at: Timestamp,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    analysis: Analysis,
    Valid(form): Valid<CreateAnalysisSurvey>,
) -> laravel::Result<Created<AnalysisSurvey>> {
    if form.data_cutoff_at > laravel::now().timestamp() {
        invalid!(data_cutoff_at => "The survey data cutoff cannot be in the future.");
    }

    let Some(survey) = Survey::query()
        .filter(Survey::id.eq(form.survey_id) & Survey::deleted_at.is_null())
        .first()
        .await?
    else {
        invalid!(survey_id => "The selected survey is invalid.");
    };

    SurveyPolicy::view(Some(&user), &survey).authorize()?;

    let duplicate = AnalysisSurvey::query()
        .filter(AnalysisSurvey::analysis_id.eq(analysis.id) & AnalysisSurvey::survey_id.eq(survey.id))
        .exists()
        .await?;
    if duplicate {
        return Err(conflict("This survey is already linked to the analysis."));
    }

    let link = create!(AnalysisSurvey {
        analysis_id: analysis.id,
        survey_id: survey.id,
        data_cutoff_at: form.data_cutoff_at,
    })
    .await?;

    Ok(Created(link))
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    analysis: Analysis,
    link: AnalysisSurvey,
) -> laravel::Result<NoContent> {
    user.authorize(AnalysisPolicy::update, &analysis).await?;
    laravel::abort_if(link.analysis_id != analysis.id, 404)?;

    link.delete().await?;

    Ok(NoContent)
}
