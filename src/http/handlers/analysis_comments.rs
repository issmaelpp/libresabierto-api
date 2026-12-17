use laravel::auth::Authenticated;
use laravel::http::{Created, NoContent};
use laravel::model::{create, update};
use laravel::pagination::Paginator;
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::validation::invalid;

use crate::http::guards::optional_user;
use crate::models::{Analysis, AnalysisComment, AnalysisCommentPolicy, AnalysisPolicy, User};

#[laravel::input]
#[validate(authorize(AnalysisPolicy::comment, route("analysis")))]
pub struct CreateAnalysisComment {
    pub parent_id: Option<u64>,
    #[validate(required, max_length(5_000))]
    pub body: String,
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateAnalysisComment {
    #[validate(required, max_length(5_000))]
    pub body: String,
}

pub async fn index(analysis: Analysis, request: Request) -> laravel::Result<Json<Paginator<AnalysisComment>>> {
    let viewer = optional_user(&request).await?;
    AnalysisPolicy::view(viewer.as_ref(), &analysis).authorize()?;

    let can_moderate = viewer.is_some_and(|u| u.role.can_moderate());
    let mut query = AnalysisComment::query()
        .filter(AnalysisComment::analysis_id.eq(analysis.id) & AnalysisComment::deleted_at.is_null());

    if !can_moderate {
        query = query.filter(AnalysisComment::hidden_at.is_null());
    }

    let comments = query
        .order_by(AnalysisComment::created_at.asc())
        .order_by(AnalysisComment::id.asc())
        .paginate(20)
        .await?;

    Ok(Json(comments))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    analysis: Analysis,
    Valid(form): Valid<CreateAnalysisComment>,
) -> laravel::Result<Created<AnalysisComment>> {
    if let Some(parent_id) = form.parent_id {
        let valid_parent = AnalysisComment::query()
            .filter(
                AnalysisComment::id.eq(parent_id)
                    & AnalysisComment::analysis_id.eq(analysis.id)
                    & AnalysisComment::deleted_at.is_null()
                    & AnalysisComment::hidden_at.is_null(),
            )
            .exists()
            .await?;

        if !valid_parent {
            invalid!(parent_id => "The selected parent comment is invalid.");
        }
    }

    let comment = create!(AnalysisComment {
        analysis_id: analysis.id,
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
    analysis: Analysis,
    mut analysis_comment: AnalysisComment,
    Valid(form): Valid<UpdateAnalysisComment>,
) -> laravel::Result<Json<AnalysisComment>> {
    laravel::abort_if(
        analysis.deleted_at.is_some()
            || analysis_comment.analysis_id != analysis.id
            || (analysis.hidden_at.is_some() && !user.role.can_moderate()),
        404,
    )?;
    user.authorize(AnalysisCommentPolicy::update, &analysis_comment).await?;

    update!(analysis_comment { body: &form.body }).await?;

    Ok(Json(analysis_comment))
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    analysis: Analysis,
    mut analysis_comment: AnalysisComment,
) -> laravel::Result<NoContent> {
    laravel::abort_if(
        analysis.deleted_at.is_some()
            || analysis_comment.analysis_id != analysis.id
            || (analysis.hidden_at.is_some() && !user.role.can_moderate()),
        404,
    )?;
    user.authorize(AnalysisCommentPolicy::delete, &analysis_comment).await?;

    update!(analysis_comment {
        deleted_at: Some(laravel::now().timestamp()),
    })
    .await?;

    Ok(NoContent)
}
