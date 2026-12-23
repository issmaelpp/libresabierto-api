use laravel::auth::Authenticated;
use laravel::http::{Created, NoContent};
use laravel::model::create;
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::models::{Article, ArticlePolicy, ArticleSource, ArticleStatus, Source, User};
use crate::support::conflict;

#[laravel::input]
#[validate(authorize(ArticlePolicy::update, route("article")))]
pub struct CreateArticleSource {
    #[validate(required)]
    pub source_id: u64,
    #[validate(max_length(1_000))]
    pub note: Option<String>,
}

pub async fn store(
    article: Article,
    Valid(form): Valid<CreateArticleSource>,
) -> laravel::Result<Created<ArticleSource>> {
    let source_exists = Source::query()
        .filter(Source::id.eq(form.source_id) & Source::deleted_at.is_null())
        .exists()
        .await?;
    if !source_exists {
        invalid!(source_id => "The selected source is invalid.");
    }

    if ArticleSource::query()
        .filter(ArticleSource::article_id.eq(article.id) & ArticleSource::source_id.eq(form.source_id))
        .exists()
        .await?
    {
        return Err(conflict("This source is already linked to the article."));
    }

    let link = create!(ArticleSource {
        article_id: article.id,
        source_id: form.source_id,
        note: &form.note,
    })
    .await?;

    Ok(Created(link))
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    article: Article,
    link: ArticleSource,
) -> laravel::Result<NoContent> {
    laravel::abort_if(link.article_id != article.id, 404)?;
    user.authorize(ArticlePolicy::update, &article).await?;

    if article.status == ArticleStatus::Published {
        let remaining = ArticleSource::query()
            .filter(ArticleSource::article_id.eq(article.id))
            .get()
            .await?;
        if remaining.len() <= 1 {
            return Err(conflict("Published articles must keep at least one source."));
        }
    }

    link.delete().await?;

    Ok(NoContent)
}
