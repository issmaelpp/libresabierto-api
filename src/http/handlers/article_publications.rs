use laravel::auth::Authenticated;
use laravel::db;
use laravel::model::update;
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::actions::reputation;
use crate::models::{Article, ArticlePolicy, ArticleSource, ArticleStatus, ReputationEventReason, User};
use crate::support::conflict;

pub async fn submit_review(
    Authenticated(user): Authenticated<User>,
    mut article: Article,
) -> laravel::Result<Json<Article>> {
    user.authorize(ArticlePolicy::submit_for_review, &article).await?;

    if article.status != ArticleStatus::Draft {
        return Err(conflict("Only draft articles can be submitted for review."));
    }

    update!(article {
        status: ArticleStatus::InReview,
    })
    .await?;

    Ok(Json(article))
}

pub async fn store(Authenticated(editor): Authenticated<User>, mut article: Article) -> laravel::Result<Json<Article>> {
    editor.authorize(ArticlePolicy::publish, &article).await?;

    if article.status == ArticleStatus::Published {
        return Err(conflict("This article is already published."));
    }

    if !ArticleSource::query()
        .filter(ArticleSource::article_id.eq(article.id))
        .exists()
        .await?
    {
        invalid!(sources => "Published articles must cite at least one source.");
    }

    let first_publish = article.published_at.is_none();
    let now = laravel::now().timestamp();

    db::transaction(async |_| {
        update!(article {
            status: ArticleStatus::Published,
            editor_id: Some(editor.id),
            published_at: article.published_at.or(Some(now)),
        })
        .await?;

        if first_publish {
            reputation::record(
                article.author_id,
                10,
                ReputationEventReason::ArticlePublished,
                Some("article"),
                Some(article.id),
            )
            .await?;
        }

        Ok(())
    })
    .await?;

    Ok(Json(article))
}

pub async fn destroy(
    Authenticated(editor): Authenticated<User>,
    mut article: Article,
) -> laravel::Result<Json<Article>> {
    editor.authorize(ArticlePolicy::publish, &article).await?;

    if article.status == ArticleStatus::Archived {
        return Err(conflict("This article is already archived."));
    }

    update!(article {
        status: ArticleStatus::Archived,
        editor_id: Some(editor.id),
    })
    .await?;

    Ok(Json(article))
}
