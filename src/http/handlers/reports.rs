use laravel::auth::Authenticated;
use laravel::http::Created;
use laravel::model::create;
use laravel::pagination::Paginator;
use laravel::prelude::*;
use laravel::time::Timestamp;

use crate::actions::moderation::{ensure_target_exists, report_target_to_moderation};
use crate::models::{Report, ReportPolicy, ReportReason, ReportStatus, ReportTargetType, User};
use crate::support::conflict;

#[laravel::query]
pub struct ReportFilters {
    pub status: Option<ReportStatus>,
    pub target_type: Option<ReportTargetType>,
}

#[laravel::input]
#[validate(authorize(ReportPolicy::create))]
pub struct CreateReport {
    #[validate(required)]
    pub target_type: ReportTargetType,
    #[validate(required)]
    pub target_id: u64,
    #[validate(required)]
    pub reason: ReportReason,
    #[validate(max_length(5_000))]
    pub details: Option<String>,
}

pub async fn index(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<ReportFilters>,
) -> laravel::Result<Json<Paginator<Report>>> {
    user.authorize(ReportPolicy::view_any, ()).await?;

    let reports = Report::query()
        .filter(filters.status.map(|status| Report::status.eq(status)))
        .filter(
            filters
                .target_type
                .map(|target_type| Report::target_type.eq(target_type)),
        )
        .order_by(Report::created_at.desc())
        .order_by(Report::id.desc())
        .paginate(20)
        .await?
        .with_query_string();

    Ok(Json(reports))
}

pub async fn my_reports(Authenticated(user): Authenticated<User>) -> laravel::Result<Json<Paginator<Report>>> {
    let reports = Report::query()
        .filter(Report::reporter_id.eq(user.id))
        .order_by(Report::created_at.desc())
        .order_by(Report::id.desc())
        .paginate(20)
        .await?;

    Ok(Json(reports))
}

pub async fn show(Authenticated(user): Authenticated<User>, report: Report) -> laravel::Result<Json<Report>> {
    user.authorize(ReportPolicy::view, &report).await?;

    Ok(Json(report))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<CreateReport>,
) -> laravel::Result<Created<Report>> {
    ensure_target_exists(report_target_to_moderation(form.target_type), form.target_id).await?;

    let duplicate = Report::query()
        .filter(
            Report::reporter_id.eq(user.id)
                & Report::target_type.eq(form.target_type)
                & Report::target_id.eq(form.target_id),
        )
        .exists()
        .await?;

    if duplicate {
        return Err(conflict("You have already reported this target."));
    }

    let report = create!(Report {
        reporter_id: user.id,
        resolved_by_id: None::<u64>,
        target_type: form.target_type,
        target_id: form.target_id,
        reason: form.reason,
        details: &form.details,
        status: ReportStatus::Pending,
        resolved_at: None::<Timestamp>,
    })
    .await?;

    Ok(Created(report))
}
