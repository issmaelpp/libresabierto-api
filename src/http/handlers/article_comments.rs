use laravel::auth::Authenticated;
use laravel::http::{Created, NoContent};
use laravel::model::{create, update};
use laravel::pagination::Paginator;
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::validation::invalid;

use crate::http::guards::optional_user;
use crate::models::{Article, ArticleComment, ArticleCommentPolicy, ArticlePolicy, User};

#[laravel::input]
#[validate(authorize(ArticlePolicy::interact, route("article")))]
pub struct CreateArticleComment {
    pub parent_id: Option<u64>,
    #[validate(required, max_length(5_000))]
    pub body: String,
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateArticleComment {
    #[validate(required, max_length(5_000))]
    pub body: String,
}

pub async fn index(article: Article, request: Request) -> laravel::Result<Json<Paginator<ArticleComment>>> {
    let viewer = optional_user(&request).await?;
    ArticlePolicy::view(viewer.as_ref(), &article).authorize()?;

    let can_moderate = viewer.is_some_and(|u| u.role.can_moderate());
    let mut query = ArticleComment::query()
        .filter(ArticleComment::article_id.eq(article.id) & ArticleComment::deleted_at.is_null());

    if !can_moderate {
        query = query.filter(ArticleComment::hidden_at.is_null());
    }

    let comments = query
        .order_by(ArticleComment::created_at.asc())
        .order_by(ArticleComment::id.asc())
        .paginate(20)
        .await?;

    Ok(Json(comments))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    article: Article,
    Valid(form): Valid<CreateArticleComment>,
) -> laravel::Result<Created<ArticleComment>> {
    if let Some(parent_id) = form.parent_id {
        let valid_parent = ArticleComment::query()
            .filter(
                ArticleComment::id.eq(parent_id)
                    & ArticleComment::article_id.eq(article.id)
                    & ArticleComment::deleted_at.is_null()
                    & ArticleComment::hidden_at.is_null(),
            )
            .exists()
            .await?;

        if !valid_parent {
            invalid!(parent_id => "The selected parent comment is invalid.");
        }
    }

    let comment = create!(ArticleComment {
        article_id: article.id,
        user_id: user.id,
        parent_id: form.parent_id,
        body: &form.body,
        hidden_at: None::<Timestamp>,
    })
    .await?;

    Ok(Created(comment))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    article: Article,
    mut article_comment: ArticleComment,
    Valid(form): Valid<UpdateArticleComment>,
) -> laravel::Result<Json<ArticleComment>> {
    laravel::abort_if(
        article.deleted_at.is_some()
            || article_comment.article_id != article.id
            || (article.hidden_at.is_some() && !user.role.can_moderate()),
        404,
    )?;
    user.authorize(ArticleCommentPolicy::update, &article_comment).await?;

    update!(article_comment { body: &form.body }).await?;

    Ok(Json(article_comment))
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    article: Article,
    mut article_comment: ArticleComment,
) -> laravel::Result<NoContent> {
    laravel::abort_if(
        article.deleted_at.is_some()
            || article_comment.article_id != article.id
            || (article.hidden_at.is_some() && !user.role.can_moderate()),
        404,
    )?;
    user.authorize(ArticleCommentPolicy::delete, &article_comment).await?;

    update!(article_comment {
        deleted_at: Some(laravel::now().timestamp()),
    })
    .await?;

    Ok(NoContent)
}
