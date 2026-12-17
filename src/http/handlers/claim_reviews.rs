use laravel::auth::Authenticated;
use laravel::db;
use laravel::http::Created;
use laravel::model::{create, update};
use laravel::prelude::*;

use crate::models::{
    Analysis, AnalysisClaim, AnalysisClaimPolicy, AnalysisPolicy, ClaimReview, ClaimReviewVerdict, User,
};
use crate::support::conflict;

#[laravel::input]
#[validate(authenticated)]
pub struct CreateClaimReview {
    #[validate(required)]
    pub verdict: ClaimReviewVerdict,
    #[validate(max_length(5_000))]
    pub comment: Option<String>,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    analysis: Analysis,
    analysis_claim: AnalysisClaim,
    Valid(form): Valid<CreateClaimReview>,
) -> laravel::Result<Created<ClaimReview>> {
    laravel::abort_if(
        analysis.deleted_at.is_some() || analysis.hidden_at.is_some() || analysis_claim.analysis_id != analysis.id,
        404,
    )?;
    AnalysisPolicy::view(Some(&user), &analysis).authorize()?;
    user.authorize(AnalysisClaimPolicy::review, &analysis_claim).await?;

    let duplicate = ClaimReview::query()
        .filter(ClaimReview::claim_id.eq(analysis_claim.id) & ClaimReview::user_id.eq(user.id))
        .exists()
        .await?;

    if duplicate {
        return Err(conflict("You have already reviewed this claim."));
    }

    let now = laravel::now().timestamp();
    let review = db::transaction(async |_| {
        let mut locked_claim = AnalysisClaim::query()
            .filter(AnalysisClaim::id.eq(analysis_claim.id) & AnalysisClaim::deleted_at.is_null())
            .lock_for_update()
            .first_or_fail()
            .await?;

        let review = create!(ClaimReview {
            claim_id: locked_claim.id,
            user_id: user.id,
            verdict: form.verdict,
            comment: &form.comment,
        })
        .await?;

        if locked_claim.locked_at.is_none() {
            update!(locked_claim { locked_at: Some(now) }).await?;
        }

        Ok(review)
    })
    .await?;

    Ok(Created(review))
}
