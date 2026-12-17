use laravel::auth::Authenticated;
use laravel::http::Created;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::validation::Sometimes;

use crate::models::{Analysis, AnalysisClaim, AnalysisClaimKind, AnalysisClaimPolicy, AnalysisClaimStatus, User};
use crate::support::conflict;

#[laravel::input]
#[validate(authorize(AnalysisClaimPolicy::create, route("analysis")))]
pub struct CreateAnalysisClaim {
    #[validate(required)]
    pub kind: AnalysisClaimKind,
    #[validate(max_length(255))]
    pub title: Option<String>,
    #[validate(required, max_length(10_000))]
    pub body: String,
}

#[laravel::input(fills = AnalysisClaim)]
#[validate(authenticated)]
pub struct UpdateAnalysisClaim {
    #[validate(max_length(255))]
    pub title: Sometimes<Option<String>>,
    #[validate(required, max_length(10_000))]
    pub body: Sometimes<String>,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    analysis: Analysis,
    Valid(form): Valid<CreateAnalysisClaim>,
) -> laravel::Result<Created<AnalysisClaim>> {
    let claim = create!(AnalysisClaim {
        analysis_id: analysis.id,
        author_id: user.id,
        kind: form.kind,
        title: &form.title,
        body: &form.body,
        status: AnalysisClaimStatus::Proposed,
        hidden_at: None::<Timestamp>,
        locked_at: None::<Timestamp>,
    })
    .await?;

    Ok(Created(claim))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    analysis: Analysis,
    mut analysis_claim: AnalysisClaim,
    Valid(form): Valid<UpdateAnalysisClaim>,
) -> laravel::Result<Json<AnalysisClaim>> {
    laravel::abort_if(
        analysis.deleted_at.is_some()
            || analysis_claim.analysis_id != analysis.id
            || (analysis.hidden_at.is_some() && !user.role.can_moderate()),
        404,
    )?;
    user.authorize(AnalysisClaimPolicy::update, &analysis_claim).await?;

    if analysis_claim.locked_at.is_some() && !form.body.is_missing() {
        return Err(conflict("This claim has already been reviewed and its body is locked."));
    }

    update!(analysis_claim { ..form }).await?;

    Ok(Json(analysis_claim))
}
