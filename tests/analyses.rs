use app::models::{AnalysisClaim, User, UserRole};
use laravel::testing::prelude::*;

#[laravel::test]
async fn claims_lock_on_first_review_and_cannot_be_self_reviewed(app: Application) -> laravel::Result<()> {
    let author = User::factory().with_role(UserRole::Collaborator).create().await?;
    let reviewer = User::factory().with_role(UserRole::Collaborator).create().await?;
    let commenter = User::factory().create().await?;
    let outsider = User::factory().create().await?;

    let created = app
        .post("/api/v1/analyses")
        .acting_as(&author)
        .json(json!({ "title": "Budget analysis" }))
        .await;
    created.assert_created().assert_json_path("status", "draft");
    let analysis_id = created.json()["id"].as_u64().expect("analysis ID");

    app.get(format!("/api/v1/analyses/{analysis_id}"))
        .await
        .assert_not_found();

    let claim = app
        .post(format!("/api/v1/analyses/{analysis_id}/claims"))
        .acting_as(&author)
        .json(json!({ "kind": "hypothesis", "body": "Spending grew." }))
        .await;
    claim.assert_created().assert_json_path("status", "proposed");
    let claim_id = claim.json()["id"].as_u64().expect("claim ID");

    app.post(format!("/api/v1/analyses/{analysis_id}/claims/{claim_id}/reviews"))
        .acting_as(&author)
        .json(json!({ "verdict": "agree" }))
        .await
        .assert_forbidden();

    app.post(format!("/api/v1/analyses/{analysis_id}/claims/{claim_id}/reviews"))
        .acting_as(&reviewer)
        .json(json!({ "verdict": "agree" }))
        .await
        .assert_not_found();

    app.post(format!("/api/v1/analyses/{analysis_id}/open"))
        .acting_as(&author)
        .await
        .assert_ok()
        .assert_json_path("status", "open");

    app.post(format!("/api/v1/analyses/{analysis_id}/claims/{claim_id}/reviews"))
        .acting_as(&reviewer)
        .json(json!({ "verdict": "agree" }))
        .await
        .assert_created();

    let locked_claim = AnalysisClaim::find(claim_id).await?.expect("claim stored");
    assert!(locked_claim.locked_at.is_some(), "first review locks the claim body");

    app.post(format!("/api/v1/analyses/{analysis_id}/claims/{claim_id}/reviews"))
        .acting_as(&reviewer)
        .json(json!({ "verdict": "disagree" }))
        .await
        .assert_status(409);

    app.patch(format!("/api/v1/analyses/{analysis_id}/claims/{claim_id}"))
        .acting_as(&author)
        .json(json!({ "body": "Edited after review." }))
        .await
        .assert_status(409);

    app.patch(format!("/api/v1/analyses/{analysis_id}/claims/{claim_id}"))
        .acting_as(&author)
        .json(json!({ "title": "A clearer title" }))
        .await
        .assert_ok()
        .assert_json_path("title", "A clearer title");

    let comment = app
        .post(format!("/api/v1/analyses/{analysis_id}/comments"))
        .acting_as(&commenter)
        .json(json!({ "body": "Useful context." }))
        .await;
    comment.assert_created();
    let comment_id = comment.json()["id"].as_u64().expect("comment ID");

    let other = app
        .post("/api/v1/analyses")
        .acting_as(&author)
        .json(json!({ "title": "Second analysis" }))
        .await;
    other.assert_created();
    let other_id = other.json()["id"].as_u64().expect("analysis ID");

    app.patch(format!("/api/v1/analyses/{other_id}/comments/{comment_id}"))
        .acting_as(&commenter)
        .json(json!({ "body": "Wrong analysis." }))
        .await
        .assert_not_found();

    app.patch(format!("/api/v1/analyses/{analysis_id}/comments/{comment_id}"))
        .acting_as(&outsider)
        .json(json!({ "body": "Not mine." }))
        .await
        .assert_forbidden();

    app.post(format!("/api/v1/analyses/{analysis_id}/publication"))
        .acting_as(&author)
        .await
        .assert_ok()
        .assert_json_path("status", "published");

    app.get(format!("/api/v1/analyses/{analysis_id}")).await.assert_ok();

    assert_eq!(User::find_or_fail(author.id).await?.reputation_points, 10);

    Ok(())
}
