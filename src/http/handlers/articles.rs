use laravel::auth::Authenticated;
use laravel::db;
use laravel::http::{Created, NoContent};
use laravel::model::{create, update};
use laravel::pagination::Paginator;
use laravel::prelude::*;
use laravel::str::Str;
use laravel::time::Timestamp;
use laravel::validation::{Sometimes, invalid};
use serde_json::{Value, json};

use crate::http::guards::optional_user;
use crate::models::{
    Article, ArticleKind, ArticlePolicy, ArticleRevision, ArticleSource, ArticleStatus, Category, Media, Source, User,
};

#[laravel::query]
pub struct ArticleFilters {
    pub status: Option<ArticleStatus>,
    pub kind: Option<ArticleKind>,
    pub category_id: Option<u64>,
    #[serde(default)]
    pub mine: bool,
    #[serde(default)]
    pub include_hidden: bool,
}

#[laravel::input]
#[validate(authorize(ArticlePolicy::create))]
pub struct CreateArticle {
    #[validate(required, max_length(255))]
    pub title: String,
    #[validate(max_length(255))]
    pub slug: Option<String>,
    #[validate(max_length(1_000))]
    pub excerpt: Option<String>,
    #[validate(required, max_length(100_000))]
    pub body: String,
    #[validate(required)]
    pub kind: ArticleKind,
    pub category_id: Option<u64>,
    pub cover_media_id: Option<u64>,
}

#[laravel::input(fills = Article)]
#[validate(authorize(ArticlePolicy::update, route("article")))]
pub struct UpdateArticle {
    #[validate(required, max_length(255))]
    pub title: Sometimes<String>,
    #[validate(max_length(1_000))]
    pub excerpt: Sometimes<Option<String>>,
    #[validate(required, max_length(100_000))]
    pub body: Sometimes<String>,
    pub kind: Sometimes<ArticleKind>,
    pub category_id: Sometimes<Option<u64>>,
    pub cover_media_id: Sometimes<Option<u64>>,
    #[fill(skip)]
    #[validate(max_length(500))]
    pub change_summary: Option<String>,
}

pub async fn index(
    Query(filters): Query<ArticleFilters>,
    request: Request,
) -> laravel::Result<Json<Paginator<Article>>> {
    let viewer = optional_user(&request).await?;
    let mut query = Article::query().filter(Article::deleted_at.is_null());

    let can_moderate = viewer.as_ref().is_some_and(|u| u.role.can_moderate());
    let can_editorial = viewer.as_ref().is_some_and(|u| u.role.can_publish_editorial());

    if !(can_moderate && filters.include_hidden) {
        query = query.filter(Article::hidden_at.is_null());
    }

    if filters.mine {
        let Some(ref user) = viewer else {
            laravel::abort!(401, "Unauthenticated.");
        };
        query = query.filter(Article::author_id.eq(user.id));
        if let Some(status) = filters.status {
            query = query.filter(Article::status.eq(status));
        }
    } else if let Some(status) = filters.status {
        if status != ArticleStatus::Published && !can_editorial {
            laravel::abort!(403, "Only editors or administrators may list non-published articles.");
        }
        query = query.filter(Article::status.eq(status));
    } else if !can_editorial {
        query = query.filter(Article::status.eq(ArticleStatus::Published));
    }

    if let Some(kind) = filters.kind {
        query = query.filter(Article::kind.eq(kind));
    }
    if let Some(category_id) = filters.category_id {
        query = query.filter(Article::category_id.eq(category_id));
    }

    let articles = query
        .order_by(Article::published_at.desc())
        .order_by(Article::created_at.desc())
        .order_by(Article::id.desc())
        .paginate(20)
        .await?
        .with_query_string();

    Ok(Json(articles))
}

pub async fn show(article: Article, request: Request) -> laravel::Result<Json<Value>> {
    let viewer = optional_user(&request).await?;
    ArticlePolicy::view(viewer.as_ref(), &article).authorize()?;

    let revisions = ArticleRevision::query()
        .filter(ArticleRevision::article_id.eq(article.id))
        .order_by(ArticleRevision::created_at.desc())
        .order_by(ArticleRevision::id.desc())
        .get()
        .await?;

    let links = ArticleSource::query()
        .filter(ArticleSource::article_id.eq(article.id))
        .order_by(ArticleSource::id)
        .get()
        .await?;
    let mut sources = Vec::with_capacity(links.len());
    for link in links {
        let source = Source::find_or_fail(link.source_id).await?;
        sources.push(json!({
            "id": link.id,
            "note": link.note,
            "source": source,
        }));
    }

    Ok(Json(json!({
        "article": article,
        "revisions": revisions,
        "sources": sources,
    })))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<CreateArticle>,
) -> laravel::Result<Created<Article>> {
    validate_relations(form.category_id, form.cover_media_id).await?;

    let slug = form.slug.unwrap_or_else(|| form.title.slug());
    if Article::query()
        .filter(Article::slug.eq(slug.as_str()) & Article::deleted_at.is_null())
        .exists()
        .await?
    {
        invalid!(slug => "The article slug has already been taken.");
    }

    let article = db::transaction(async |_| {
        let article = create!(Article {
            author_id: user.id,
            editor_id: None::<u64>,
            category_id: form.category_id,
            cover_media_id: form.cover_media_id,
            title: &form.title,
            slug: &slug,
            excerpt: &form.excerpt,
            body: &form.body,
            kind: form.kind,
            status: ArticleStatus::Draft,
            published_at: None::<Timestamp>,
            hidden_at: None::<Timestamp>,
        })
        .await?;

        create!(ArticleRevision {
            article_id: article.id,
            editor_id: user.id,
            title: &article.title,
            body: &article.body,
            change_summary: Some("Initial draft".to_owned()),
            is_correction: false,
        })
        .await?;

        Ok(article)
    })
    .await?;

    Ok(Created(article))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    mut article: Article,
    Valid(form): Valid<UpdateArticle>,
) -> laravel::Result<Json<Article>> {
    let category_id = match form.category_id {
        Sometimes::Present(id) => id,
        Sometimes::Missing => None,
    };
    let cover_media_id = match form.cover_media_id {
        Sometimes::Present(id) => id,
        Sometimes::Missing => None,
    };
    validate_relations(category_id, cover_media_id).await?;

    let content_changed = !form.title.is_missing() || !form.body.is_missing();
    let is_correction = article.status == ArticleStatus::Published;
    let change_summary = form.change_summary.clone();
    if is_correction
        && content_changed
        && change_summary
            .as_deref()
            .map_or(true, |summary| summary.trim().is_empty())
    {
        invalid!(change_summary => "Published article corrections require a change summary.");
    }

    db::transaction(async |_| {
        update!(article { ..form }).await?;

        if content_changed {
            create!(ArticleRevision {
                article_id: article.id,
                editor_id: user.id,
                title: &article.title,
                body: &article.body,
                change_summary: &change_summary,
                is_correction,
            })
            .await?;
        }

        Ok(())
    })
    .await?;

    Ok(Json(article))
}

pub async fn destroy(Authenticated(user): Authenticated<User>, mut article: Article) -> laravel::Result<NoContent> {
    user.authorize(ArticlePolicy::delete, &article).await?;

    update!(article {
        deleted_at: Some(laravel::now().timestamp()),
    })
    .await?;

    Ok(NoContent)
}

async fn validate_relations(category_id: Option<u64>, cover_media_id: Option<u64>) -> laravel::Result<()> {
    if let Some(category_id) = category_id
        && !Category::query()
            .filter(Category::id.eq(category_id) & Category::deleted_at.is_null())
            .exists()
            .await?
    {
        invalid!(category_id => "The selected category is invalid.");
    }

    if let Some(media_id) = cover_media_id
        && !Media::query()
            .filter(Media::id.eq(media_id) & Media::deleted_at.is_null())
            .exists()
            .await?
    {
        invalid!(cover_media_id => "The selected cover media is invalid.");
    }

    Ok(())
}
