use app::models::{Article, Report, ReportStatus, User, UserRole};
use laravel::testing::prelude::*;

async fn published_article(app: &Application) -> laravel::Result<(User, u64)> {
    let author = User::factory().with_role(UserRole::Collaborator).create().await?;
    let editor = User::factory().with_role(UserRole::Editor).create().await?;

    let created = app
        .post("/api/v1/articles")
        .acting_as(&author)
        .json(json!({ "title": "Reported story", "body": "Body.", "kind": "news" }))
        .await;
    created.assert_created();
    let article_id = created.json()["id"].as_u64().expect("article ID");

    let source = app
        .post("/api/v1/sources")
        .acting_as(&author)
        .json(json!({
            "title": "Official record",
            "url": "https://records.example.org/doc",
            "kind": "official_document",
        }))
        .await;
    source.assert_created();
    let source_id = source.json()["id"].as_u64().expect("source ID");

    app.post(format!("/api/v1/articles/{article_id}/sources"))
        .acting_as(&author)
        .json(json!({ "source_id": source_id }))
        .await
        .assert_created();

    app.post(format!("/api/v1/articles/{article_id}/publication"))
        .acting_as(&editor)
        .await
        .assert_ok();

    Ok((author, article_id))
}

#[laravel::test]
async fn moderators_hide_content_and_resolve_reports(app: Application) -> laravel::Result<()> {
    let (_author, article_id) = published_article(&app).await?;
    let reporter = User::factory().create().await?;
    let outsider = User::factory().create().await?;
    let moderator = User::factory().with_role(UserRole::Moderator).create().await?;

    let report = app
        .post("/api/v1/reports")
        .acting_as(&reporter)
        .json(json!({
            "target_type": "article",
            "target_id": article_id,
            "reason": "spam",
        }))
        .await;
    report.assert_created().assert_json_path("status", "pending");
    let report_id = report.json()["id"].as_u64().expect("report ID");

    app.post("/api/v1/reports")
        .acting_as(&reporter)
        .json(json!({
            "target_type": "article",
            "target_id": article_id,
            "reason": "spam",
        }))
        .await
        .assert_status(409);

    app.get("/api/v1/reports").acting_as(&outsider).await.assert_forbidden();
    app.get(format!("/api/v1/reports/{report_id}"))
        .acting_as(&outsider)
        .await
        .assert_not_found();

    app.post("/api/v1/moderation/actions")
        .acting_as(&outsider)
        .json(json!({
            "target_type": "article",
            "target_id": article_id,
            "action_type": "hide",
        }))
        .await
        .assert_forbidden();

    app.post("/api/v1/moderation/actions")
        .acting_as(&moderator)
        .json(json!({
            "report_id": report_id,
            "target_type": "article",
            "target_id": article_id,
            "action_type": "hide",
            "reason": "Spam content.",
        }))
        .await
        .assert_created();

    app.get(format!("/api/v1/articles/{article_id}"))
        .await
        .assert_not_found();
    assert!(Article::find(article_id).await?.expect("article").hidden_at.is_some());

    let resolved = Report::find(report_id).await?.expect("report stored");
    assert_eq!(resolved.status, ReportStatus::Resolved);
    assert_eq!(User::find_or_fail(reporter.id).await?.reputation_points, 5);

    app.post("/api/v1/moderation/actions")
        .acting_as(&moderator)
        .json(json!({
            "report_id": report_id,
            "target_type": "article",
            "target_id": article_id,
            "action_type": "restore",
        }))
        .await
        .assert_status(409);

    app.post("/api/v1/moderation/actions")
        .acting_as(&moderator)
        .json(json!({
            "target_type": "article",
            "target_id": article_id,
            "action_type": "restore",
        }))
        .await
        .assert_created();

    app.get(format!("/api/v1/articles/{article_id}")).await.assert_ok();

    Ok(())
}

#[laravel::test]
async fn moderators_cannot_suspend_moderators_or_admins(app: Application) -> laravel::Result<()> {
    let moderator = User::factory().with_role(UserRole::Moderator).create().await?;
    let admin = User::factory().with_role(UserRole::Admin).create().await?;
    let target = User::factory().create().await?;

    let login = app
        .post("/api/v1/login")
        .json(json!({ "email": target.email, "password": "password" }))
        .await;
    login.assert_ok();
    let target_token = login.json()["token"].as_str().expect("target token").to_owned();

    app.post("/api/v1/moderation/actions")
        .acting_as(&moderator)
        .json(json!({
            "target_type": "user",
            "target_id": admin.id,
            "action_type": "suspend_user",
        }))
        .await
        .assert_forbidden();

    app.post("/api/v1/moderation/actions")
        .acting_as(&moderator)
        .json(json!({
            "target_type": "user",
            "target_id": target.id,
            "action_type": "suspend_user",
        }))
        .await
        .assert_created();

    assert!(User::find_or_fail(target.id).await?.suspended_at.is_some());
    app.get("/api/v1/me").token(&target_token).await.assert_unauthorized();

    app.post("/api/v1/moderation/actions")
        .acting_as(&moderator)
        .json(json!({
            "target_type": "user",
            "target_id": moderator.id,
            "action_type": "suspend_user",
        }))
        .await
        .assert_forbidden();

    Ok(())
}
