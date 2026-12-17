use laravel::db;
use laravel::model::{create, update};
use laravel::time::Timestamp;
use laravel::validation::invalid;

use crate::actions::{accounts, reputation};
use crate::models::{
    Analysis, AnalysisClaim, AnalysisComment, Article, ArticleComment, Dataset, InformationRequest, ModerationAction,
    ModerationActionType, ModerationTargetType, Report, ReportStatus, ReportTargetType, ReputationEventReason, Survey,
    User,
};
use crate::support::conflict;

pub async fn apply(
    moderator: &User,
    target_type: ModerationTargetType,
    target_id: u64,
    action_type: ModerationActionType,
    report_id: Option<u64>,
    reason: Option<String>,
) -> laravel::Result<ModerationAction> {
    let now = laravel::now().timestamp();

    db::transaction(async |_| {
        match action_type {
            ModerationActionType::SuspendUser | ModerationActionType::UnsuspendUser => {
                if target_type != ModerationTargetType::User {
                    invalid!(action_type => "User suspension actions require target_type `user`.");
                }
                apply_user_suspension(moderator, target_id, action_type, now).await?;
            }
            ModerationActionType::Hide | ModerationActionType::Restore => {
                if target_type == ModerationTargetType::User {
                    invalid!(action_type => "Hide and restore actions apply only to content targets, not `user`.");
                }
                apply_content_visibility(target_type, target_id, action_type, now).await?;
            }
            ModerationActionType::Warn => {
                ensure_target_exists(target_type, target_id).await?;
            }
            ModerationActionType::DismissReport => {
                if report_id.is_none() {
                    invalid!(report_id => "Dismissing a report requires `report_id`.");
                }
                ensure_target_exists(target_type, target_id).await?;
            }
        }

        if let Some(report_id) = report_id {
            let mut report = Report::query()
                .filter(Report::id.eq(report_id))
                .lock_for_update()
                .first_or_fail()
                .await?;

            if !target_matches_report(target_type, report.target_type) || report.target_id != target_id {
                invalid!(report_id => "The report does not match the specified target.");
            }
            if matches!(report.status, ReportStatus::Resolved | ReportStatus::Dismissed) {
                return Err(conflict("This report has already been resolved."));
            }

            let new_status = match action_type {
                ModerationActionType::DismissReport => ReportStatus::Dismissed,
                _ => ReportStatus::Resolved,
            };

            update!(report {
                status: new_status,
                resolved_by_id: Some(moderator.id),
                resolved_at: Some(now),
            })
            .await?;

            if new_status == ReportStatus::Resolved && report.reporter_id != moderator.id {
                reputation::record(
                    report.reporter_id,
                    5,
                    ReputationEventReason::ReportUpheld,
                    Some("report"),
                    Some(report.id),
                )
                .await?;
            }
        }

        create!(ModerationAction {
            moderator_id: moderator.id,
            report_id,
            target_type,
            target_id,
            action_type,
            reason: &reason,
        })
        .await
    })
    .await
}

async fn apply_user_suspension(
    moderator: &User,
    target_id: u64,
    action_type: ModerationActionType,
    now: Timestamp,
) -> laravel::Result<()> {
    if moderator.id == target_id {
        laravel::abort!(403, "You cannot suspend or unsuspend your own account.");
    }

    let mut target = User::query()
        .filter(User::id.eq(target_id) & User::deleted_at.is_null())
        .lock_for_update()
        .first_or_fail()
        .await?;

    if !moderator.role.is_admin() && target.role.can_moderate() {
        laravel::abort!(
            403,
            "Moderators cannot suspend or unsuspend moderators or administrators."
        );
    }
    if target.anonymized_at.is_some() {
        return Err(conflict("Cannot suspend or unsuspend an anonymized account."));
    }

    match action_type {
        ModerationActionType::SuspendUser => {
            update!(target {
                suspended_at: Some(now),
            })
            .await?;
            accounts::revoke_all_tokens(target.id).await?;
        }
        ModerationActionType::UnsuspendUser => {
            update!(target {
                suspended_at: None::<Timestamp>,
            })
            .await?;
        }
        _ => {}
    }

    Ok(())
}

async fn apply_content_visibility(
    target_type: ModerationTargetType,
    target_id: u64,
    action_type: ModerationActionType,
    now: Timestamp,
) -> laravel::Result<()> {
    let hidden_at = match action_type {
        ModerationActionType::Hide => Some(now),
        ModerationActionType::Restore => None,
        _ => return Ok(()),
    };

    match target_type {
        ModerationTargetType::Article => {
            let mut record = Article::query()
                .filter(Article::id.eq(target_id) & Article::deleted_at.is_null())
                .lock_for_update()
                .first_or_fail()
                .await?;
            update!(record { hidden_at }).await?;
        }
        ModerationTargetType::ArticleComment => {
            let mut record = ArticleComment::query()
                .filter(ArticleComment::id.eq(target_id) & ArticleComment::deleted_at.is_null())
                .lock_for_update()
                .first_or_fail()
                .await?;
            update!(record { hidden_at }).await?;
        }
        ModerationTargetType::Analysis => {
            let mut record = Analysis::query()
                .filter(Analysis::id.eq(target_id) & Analysis::deleted_at.is_null())
                .lock_for_update()
                .first_or_fail()
                .await?;
            update!(record { hidden_at }).await?;
        }
        ModerationTargetType::AnalysisComment => {
            let mut record = AnalysisComment::query()
                .filter(AnalysisComment::id.eq(target_id) & AnalysisComment::deleted_at.is_null())
                .lock_for_update()
                .first_or_fail()
                .await?;
            update!(record { hidden_at }).await?;
        }
        ModerationTargetType::AnalysisClaim => {
            let mut record = AnalysisClaim::query()
                .filter(AnalysisClaim::id.eq(target_id) & AnalysisClaim::deleted_at.is_null())
                .lock_for_update()
                .first_or_fail()
                .await?;
            update!(record { hidden_at }).await?;
        }
        ModerationTargetType::Dataset => {
            let mut record = Dataset::query()
                .filter(Dataset::id.eq(target_id) & Dataset::deleted_at.is_null())
                .lock_for_update()
                .first_or_fail()
                .await?;
            update!(record { hidden_at }).await?;
        }
        ModerationTargetType::Survey => {
            let mut record = Survey::query()
                .filter(Survey::id.eq(target_id) & Survey::deleted_at.is_null())
                .lock_for_update()
                .first_or_fail()
                .await?;
            update!(record { hidden_at }).await?;
        }
        ModerationTargetType::InformationRequest => {
            let mut record = InformationRequest::query()
                .filter(InformationRequest::id.eq(target_id) & InformationRequest::deleted_at.is_null())
                .lock_for_update()
                .first_or_fail()
                .await?;
            update!(record { hidden_at }).await?;
        }
        ModerationTargetType::User => {}
    }

    Ok(())
}

pub async fn ensure_target_exists(target_type: ModerationTargetType, target_id: u64) -> laravel::Result<()> {
    let exists = match target_type {
        ModerationTargetType::Article => {
            Article::query()
                .filter(Article::id.eq(target_id) & Article::deleted_at.is_null())
                .exists()
                .await?
        }
        ModerationTargetType::ArticleComment => {
            ArticleComment::query()
                .filter(ArticleComment::id.eq(target_id) & ArticleComment::deleted_at.is_null())
                .exists()
                .await?
        }
        ModerationTargetType::Analysis => {
            Analysis::query()
                .filter(Analysis::id.eq(target_id) & Analysis::deleted_at.is_null())
                .exists()
                .await?
        }
        ModerationTargetType::AnalysisComment => {
            AnalysisComment::query()
                .filter(AnalysisComment::id.eq(target_id) & AnalysisComment::deleted_at.is_null())
                .exists()
                .await?
        }
        ModerationTargetType::AnalysisClaim => {
            AnalysisClaim::query()
                .filter(AnalysisClaim::id.eq(target_id) & AnalysisClaim::deleted_at.is_null())
                .exists()
                .await?
        }
        ModerationTargetType::Dataset => {
            Dataset::query()
                .filter(Dataset::id.eq(target_id) & Dataset::deleted_at.is_null())
                .exists()
                .await?
        }
        ModerationTargetType::Survey => {
            Survey::query()
                .filter(Survey::id.eq(target_id) & Survey::deleted_at.is_null())
                .exists()
                .await?
        }
        ModerationTargetType::InformationRequest => {
            InformationRequest::query()
                .filter(InformationRequest::id.eq(target_id) & InformationRequest::deleted_at.is_null())
                .exists()
                .await?
        }
        ModerationTargetType::User => {
            User::query()
                .filter(User::id.eq(target_id) & User::deleted_at.is_null())
                .exists()
                .await?
        }
    };

    laravel::abort_if(!exists, 404)
}

pub fn report_target_to_moderation(target: ReportTargetType) -> ModerationTargetType {
    match target {
        ReportTargetType::Article => ModerationTargetType::Article,
        ReportTargetType::ArticleComment => ModerationTargetType::ArticleComment,
        ReportTargetType::Analysis => ModerationTargetType::Analysis,
        ReportTargetType::AnalysisComment => ModerationTargetType::AnalysisComment,
        ReportTargetType::AnalysisClaim => ModerationTargetType::AnalysisClaim,
        ReportTargetType::Dataset => ModerationTargetType::Dataset,
        ReportTargetType::Survey => ModerationTargetType::Survey,
        ReportTargetType::InformationRequest => ModerationTargetType::InformationRequest,
        ReportTargetType::User => ModerationTargetType::User,
    }
}

fn target_matches_report(moderation: ModerationTargetType, report: ReportTargetType) -> bool {
    moderation == report_target_to_moderation(report)
}
