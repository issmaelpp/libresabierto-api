use laravel::auth::Authenticated;
use laravel::db;
use laravel::model::update;
use laravel::prelude::*;

use crate::actions::reputation;
use crate::models::{Analysis, AnalysisPolicy, AnalysisStatus, ReputationEventReason, User};
use crate::support::conflict;

pub async fn open(Authenticated(user): Authenticated<User>, mut analysis: Analysis) -> laravel::Result<Json<Analysis>> {
    user.authorize(AnalysisPolicy::publish, &analysis).await?;

    if analysis.status == AnalysisStatus::Open {
        return Err(conflict("This analysis is already open."));
    }
    if analysis.status == AnalysisStatus::Published {
        return Err(conflict("A published analysis cannot be reopened."));
    }
    if analysis.status == AnalysisStatus::Archived {
        return Err(conflict("An archived analysis cannot be reopened."));
    }

    update!(analysis {
        status: AnalysisStatus::Open,
    })
    .await?;

    Ok(Json(analysis))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    mut analysis: Analysis,
) -> laravel::Result<Json<Analysis>> {
    user.authorize(AnalysisPolicy::publish, &analysis).await?;

    if analysis.status == AnalysisStatus::Published {
        return Err(conflict("This analysis is already published."));
    }
    if analysis.status == AnalysisStatus::Archived {
        return Err(conflict("An archived analysis cannot be published."));
    }

    let first_publish = analysis.published_at.is_none();
    let now = laravel::now().timestamp();

    db::transaction(async |_| {
        update!(analysis {
            status: AnalysisStatus::Published,
            published_at: analysis.published_at.or(Some(now)),
        })
        .await?;

        if first_publish {
            reputation::record(
                analysis.author_id,
                10,
                ReputationEventReason::AnalysisPublished,
                Some("analysis"),
                Some(analysis.id),
            )
            .await?;
        }

        Ok(())
    })
    .await?;

    Ok(Json(analysis))
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    mut analysis: Analysis,
) -> laravel::Result<Json<Analysis>> {
    user.authorize(AnalysisPolicy::publish, &analysis).await?;

    if analysis.status == AnalysisStatus::Archived {
        return Err(conflict("This analysis is already archived."));
    }

    update!(analysis {
        status: AnalysisStatus::Archived,
    })
    .await?;

    Ok(Json(analysis))
}
