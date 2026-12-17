use laravel::auth::Authenticated;
use laravel::db;
use laravel::model::update;
use laravel::prelude::*;

use crate::actions::reputation;
use crate::models::{Dataset, DatasetPolicy, DatasetStatus, ReputationEventReason, User};
use crate::support::conflict;

pub async fn store(
    Authenticated(user): Authenticated<User>,
    mut dataset: Dataset,
) -> laravel::Result<Json<Dataset>> {
    user.authorize(DatasetPolicy::publish, &dataset).await?;

    if dataset.status == DatasetStatus::Published {
        return Err(conflict("This dataset is already published."));
    }

    let first_publish = dataset.published_at.is_none();
    let now = laravel::now().timestamp();

    db::transaction(async |_| {
        update!(dataset {
            status: DatasetStatus::Published,
            published_at: dataset.published_at.or(Some(now)),
        })
        .await?;

        if first_publish {
            reputation::record(
                dataset.owner_id,
                10,
                ReputationEventReason::DatasetPublished,
                Some("dataset"),
                Some(dataset.id),
            )
            .await?;
        }

        Ok(())
    })
    .await?;

    Ok(Json(dataset))
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    mut dataset: Dataset,
) -> laravel::Result<Json<Dataset>> {
    user.authorize(DatasetPolicy::publish, &dataset).await?;

    if dataset.status == DatasetStatus::Archived {
        return Err(conflict("This dataset is already archived."));
    }

    update!(dataset {
        status: DatasetStatus::Archived,
    })
    .await?;

    Ok(Json(dataset))
}
