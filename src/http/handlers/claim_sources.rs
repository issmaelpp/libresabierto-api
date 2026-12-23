use laravel::auth::Authenticated;
use laravel::http::{Created, NoContent};
use laravel::model::create;
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::models::{Analysis, AnalysisClaim, AnalysisClaimPolicy, ClaimSource, ClaimSourceStance, Source, User};
use crate::support::conflict;

#[laravel::input]
#[validate(authorize(AnalysisClaimPolicy::create, route("analysis")))]
pub struct CreateClaimSource {
    #[validate(required)]
    pub source_id: u64,
    #[validate(required)]
    pub stance: ClaimSourceStance,
    #[validate(max_length(2_000))]
    pub excerpt: Option<String>,
}

pub async fn store(
    analysis: Analysis,
    analysis_claim: AnalysisClaim,
    Valid(form): Valid<CreateClaimSource>,
) -> laravel::Result<Created<ClaimSource>> {
    ensure_visible_claim(&analysis, &analysis_claim)?;

    let source_exists = Source::query()
        .filter(Source::id.eq(form.source_id) & Source::deleted_at.is_null())
        .exists()
        .await?;
    if !source_exists {
        invalid!(source_id => "The selected source is invalid.");
    }

    let duplicate = ClaimSource::query()
        .filter(ClaimSource::claim_id.eq(analysis_claim.id) & ClaimSource::source_id.eq(form.source_id))
        .exists()
        .await?;
    if duplicate {
        return Err(conflict("This source is already linked to the claim."));
    }

    let evidence = create!(ClaimSource {
        claim_id: analysis_claim.id,
        source_id: form.source_id,
        stance: form.stance,
        excerpt: &form.excerpt,
    })
    .await?;

    Ok(Created(evidence))
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    analysis: Analysis,
    analysis_claim: AnalysisClaim,
    evidence: ClaimSource,
) -> laravel::Result<NoContent> {
    AnalysisClaimPolicy::create(&user, &analysis).authorize()?;
    ensure_visible_claim(&analysis, &analysis_claim)?;
    laravel::abort_if(evidence.claim_id != analysis_claim.id, 404)?;

    evidence.delete().await?;

    Ok(NoContent)
}

fn ensure_visible_claim(analysis: &Analysis, claim: &AnalysisClaim) -> laravel::Result<()> {
    laravel::abort_if(
        claim.analysis_id != analysis.id || claim.deleted_at.is_some() || claim.hidden_at.is_some(),
        404,
    )
}
