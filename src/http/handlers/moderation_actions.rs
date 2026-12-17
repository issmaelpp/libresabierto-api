use laravel::auth::Authenticated;
use laravel::http::Created;
use laravel::pagination::Paginator;
use laravel::prelude::*;

use crate::actions;
use crate::models::{ModerationAction, ModerationActionPolicy, ModerationActionType, ModerationTargetType, User};

#[laravel::query]
pub struct ModerationFilters {
    pub target_type: Option<ModerationTargetType>,
    pub target_id: Option<u64>,
    pub action_type: Option<ModerationActionType>,
}

#[laravel::input]
#[validate(authorize(ModerationActionPolicy::create))]
pub struct CreateModerationAction {
    pub report_id: Option<u64>,
    #[validate(required)]
    pub target_type: ModerationTargetType,
    #[validate(required)]
    pub target_id: u64,
    #[validate(required)]
    pub action_type: ModerationActionType,
    #[validate(max_length(5_000))]
    pub reason: Option<String>,
}

pub async fn index(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<ModerationFilters>,
) -> laravel::Result<Json<Paginator<ModerationAction>>> {
    user.authorize(ModerationActionPolicy::view_any, ()).await?;

    let actions = ModerationAction::query()
        .filter(
            filters
                .target_type
                .map(|target_type| ModerationAction::target_type.eq(target_type)),
        )
        .filter(
            filters
                .target_id
                .map(|target_id| ModerationAction::target_id.eq(target_id)),
        )
        .filter(
            filters
                .action_type
                .map(|action_type| ModerationAction::action_type.eq(action_type)),
        )
        .order_by(ModerationAction::created_at.desc())
        .order_by(ModerationAction::id.desc())
        .paginate(20)
        .await?
        .with_query_string();

    Ok(Json(actions))
}

pub async fn store(
    Authenticated(moderator): Authenticated<User>,
    Valid(form): Valid<CreateModerationAction>,
) -> laravel::Result<Created<ModerationAction>> {
    let action = actions::moderation::apply(
        &moderator,
        form.target_type,
        form.target_id,
        form.action_type,
        form.report_id,
        form.reason,
    )
    .await?;

    Ok(Created(action))
}
