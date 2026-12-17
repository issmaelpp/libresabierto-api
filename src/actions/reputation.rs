use laravel::db;
use laravel::model::{create, update};

use crate::models::{ReputationEvent, ReputationEventReason, User};

pub async fn record(
    user_id: u64,
    points: i32,
    reason: ReputationEventReason,
    reference_type: Option<&str>,
    reference_id: Option<u64>,
) -> laravel::Result<Option<ReputationEvent>> {
    db::transaction(async |_| {
        let Some(mut user) = User::query()
            .filter(User::id.eq(user_id) & User::deleted_at.is_null())
            .lock_for_update()
            .first()
            .await?
        else {
            return Ok(None);
        };

        let event = create!(ReputationEvent {
            user_id: user.id,
            points,
            reason,
            reference_type: reference_type.map(str::to_owned),
            reference_id: reference_id.map(|id| id as i64),
        })
        .await?;

        update!(user {
            reputation_points += i64::from(points),
        })
        .await?;

        Ok(Some(event))
    })
    .await
}
