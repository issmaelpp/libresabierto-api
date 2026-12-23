use laravel::auth::Authenticated;
use laravel::http::{Created, NoContent};
use laravel::model::create;
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::models::{Analysis, AnalysisDatasetVersion, AnalysisPolicy, Dataset, DatasetPolicy, DatasetVersion, User};
use crate::support::conflict;

#[laravel::input]
#[validate(authorize(AnalysisPolicy::update, route("analysis")))]
pub struct CreateAnalysisDatasetVersion {
    #[validate(required)]
    pub dataset_version_id: u64,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    analysis: Analysis,
    Valid(form): Valid<CreateAnalysisDatasetVersion>,
) -> laravel::Result<Created<AnalysisDatasetVersion>> {
    let Some(version) = DatasetVersion::query()
        .filter(DatasetVersion::id.eq(form.dataset_version_id))
        .first()
        .await?
    else {
        invalid!(dataset_version_id => "The selected dataset version is invalid.");
    };

    let Some(dataset) = Dataset::query()
        .filter(Dataset::id.eq(version.dataset_id) & Dataset::deleted_at.is_null())
        .first()
        .await?
    else {
        invalid!(dataset_version_id => "The selected dataset version is invalid.");
    };

    DatasetPolicy::view(Some(&user), &dataset).authorize()?;
    if version.published_at.is_none() {
        invalid!(dataset_version_id => "Only published dataset versions can be linked to an analysis.");
    }

    let duplicate = AnalysisDatasetVersion::query()
        .filter(
            AnalysisDatasetVersion::analysis_id.eq(analysis.id)
                & AnalysisDatasetVersion::dataset_version_id.eq(version.id),
        )
        .exists()
        .await?;
    if duplicate {
        return Err(conflict("This dataset version is already linked to the analysis."));
    }

    let link = create!(AnalysisDatasetVersion {
        analysis_id: analysis.id,
        dataset_version_id: version.id,
    })
    .await?;

    Ok(Created(link))
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    analysis: Analysis,
    link: AnalysisDatasetVersion,
) -> laravel::Result<NoContent> {
    user.authorize(AnalysisPolicy::update, &analysis).await?;
    laravel::abort_if(link.analysis_id != analysis.id, 404)?;

    link.delete().await?;

    Ok(NoContent)
}
