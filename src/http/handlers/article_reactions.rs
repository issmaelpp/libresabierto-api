use laravel::auth::Authenticated;
use laravel::http::{Created, NoContent};
use laravel::model::create;
use laravel::prelude::*;

use crate::models::{Article, ArticlePolicy, ArticleReaction, ArticleReactionKind, User};
use crate::support::conflict;

#[laravel::input]
#[validate(authorize(ArticlePolicy::interact, route("article")))]
pub struct CreateArticleReaction {
    #[validate(required)]
    pub kind: ArticleReactionKind,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    article: Article,
    Valid(form): Valid<CreateArticleReaction>,
) -> laravel::Result<Created<ArticleReaction>> {
    let duplicate = ArticleReaction::query()
        .filter(
            ArticleReaction::article_id.eq(article.id)
                & ArticleReaction::user_id.eq(user.id)
                & ArticleReaction::kind.eq(form.kind),
        )
        .exists()
        .await?;

    if duplicate {
        return Err(conflict("You have already added this reaction."));
    }

    let reaction = create!(ArticleReaction {
        article_id: article.id,
        user_id: user.id,
        kind: form.kind,
    })
    .await?;

    Ok(Created(reaction))
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    article: Article,
    Params((_article_id, kind)): Params<(u64, ArticleReactionKind)>,
) -> laravel::Result<NoContent> {
    user.authorize(ArticlePolicy::interact, &article).await?;

    let reaction = ArticleReaction::query()
        .filter(
            ArticleReaction::article_id.eq(article.id)
                & ArticleReaction::user_id.eq(user.id)
                & ArticleReaction::kind.eq(kind),
        )
        .first_or_fail()
        .await?;

    reaction.delete().await?;

    Ok(NoContent)
}
