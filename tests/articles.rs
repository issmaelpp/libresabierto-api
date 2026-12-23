use app::models::{User, UserRole};
use laravel::testing::prelude::*;

async fn create_draft_article(app: &Application, author: &User, title: &str) -> laravel::Result<u64> {
    let response = app
        .post("/api/v1/articles")
        .acting_as(author)
        .json(json!({ "title": title, "body": "Article body.", "kind": "news" }))
        .await;
    response.assert_created().assert_json_path("status", "draft");

    Ok(response.json()["id"]
        .as_u64()
        .expect("creation response includes the article ID"))
}

async fn create_source(app: &Application, author: &User) -> laravel::Result<u64> {
    let response = app
        .post("/api/v1/sources")
        .acting_as(author)
        .json(json!({
            "title": "Official record",
            "publisher": "Public agency",
            "url": "https://records.example.org/doc",
            "archived_url": "https://archive.example.org/doc",
            "kind": "official_document",
        }))
        .await;
    response.assert_created();

    Ok(response.json()["id"].as_u64().expect("source ID"))
}

async fn link_source(app: &Application, author: &User, article_id: u64, source_id: u64) -> laravel::Result<()> {
    app.post(format!("/api/v1/articles/{article_id}/sources"))
        .acting_as(author)
        .json(json!({ "source_id": source_id, "note": "Supporting evidence" }))
        .await
        .assert_created();

    Ok(())
}

async fn published_article(app: &Application, author: &User, editor: &User, title: &str) -> laravel::Result<u64> {
    let article_id = create_draft_article(app, author, title).await?;
    let source_id = create_source(app, author).await?;
    link_source(app, author, article_id, source_id).await?;
    app.post(format!("/api/v1/articles/{article_id}/publication"))
        .acting_as(editor)
        .await
        .assert_ok()
        .assert_json_path("status", "published");

    Ok(article_id)
}

#[laravel::test]
async fn only_collaborators_create_articles_and_guests_only_see_published(app: Application) -> laravel::Result<()> {
    let author = User::factory().with_role(UserRole::Collaborator).create().await?;
    let editor = User::factory().with_role(UserRole::Editor).create().await?;
    let citizen = User::factory().create().await?;
    let other_collaborator = User::factory().with_role(UserRole::Collaborator).create().await?;

    app.post("/api/v1/articles")
        .json(json!({ "title": "Guest post", "body": "Body.", "kind": "news" }))
        .await
        .assert_unauthorized();

    app.post("/api/v1/articles")
        .acting_as(&citizen)
        .json(json!({ "title": "Citizen post", "body": "Body.", "kind": "news" }))
        .await
        .assert_forbidden();

    let article_id = create_draft_article(&app, &author, "Draft story").await?;

    app.get(format!("/api/v1/articles/{article_id}"))
        .await
        .assert_not_found();
    app.get("/api/v1/articles")
        .await
        .assert_ok()
        .assert_json_path("total", 0);

    app.patch(format!("/api/v1/articles/{article_id}"))
        .acting_as(&other_collaborator)
        .json(json!({ "title": "Hijacked" }))
        .await
        .assert_not_found();

    app.patch(format!("/api/v1/articles/{article_id}"))
        .acting_as(&author)
        .json(json!({ "title": "Draft story, revised" }))
        .await
        .assert_ok()
        .assert_json_path("title", "Draft story, revised");

    app.post(format!("/api/v1/articles/{article_id}/publication"))
        .acting_as(&author)
        .await
        .assert_forbidden();

    app.post(format!("/api/v1/articles/{article_id}/review-submissions"))
        .acting_as(&author)
        .await
        .assert_ok()
        .assert_json_path("status", "in_review");

    let source_id = create_source(&app, &author).await?;
    link_source(&app, &author, article_id, source_id).await?;
    app.post(format!("/api/v1/articles/{article_id}/publication"))
        .acting_as(&editor)
        .await
        .assert_ok()
        .assert_json_path("status", "published");

    app.post(format!("/api/v1/articles/{article_id}/publication"))
        .acting_as(&editor)
        .await
        .assert_status(409);

    app.get(format!("/api/v1/articles/{article_id}")).await.assert_ok();
    app.get("/api/v1/articles")
        .await
        .assert_ok()
        .assert_json_path("total", 1);

    assert_eq!(User::find_or_fail(author.id).await?.reputation_points, 10);

    Ok(())
}

#[laravel::test]
async fn verified_users_can_comment_and_react_on_published_articles(app: Application) -> laravel::Result<()> {
    let author = User::factory().with_role(UserRole::Collaborator).create().await?;
    let editor = User::factory().with_role(UserRole::Editor).create().await?;
    let commenter = User::factory().create().await?;
    let outsider = User::factory().create().await?;

    let article_id = published_article(&app, &author, &editor, "Commentable story").await?;
    let other_id = published_article(&app, &author, &editor, "Another story").await?;
    let draft_id = create_draft_article(&app, &author, "Unpublished story").await?;

    app.post(format!("/api/v1/articles/{draft_id}/comments"))
        .acting_as(&commenter)
        .json(json!({ "body": "Too soon." }))
        .await
        .assert_not_found();

    let comment = app
        .post(format!("/api/v1/articles/{article_id}/comments"))
        .acting_as(&commenter)
        .json(json!({ "body": "Great reporting." }))
        .await;
    comment.assert_created();
    let comment_id = comment.json()["id"].as_u64().expect("comment ID");

    app.patch(format!("/api/v1/articles/{article_id}/comments/{comment_id}"))
        .acting_as(&outsider)
        .json(json!({ "body": "Not mine." }))
        .await
        .assert_forbidden();

    app.patch(format!("/api/v1/articles/{other_id}/comments/{comment_id}"))
        .acting_as(&commenter)
        .json(json!({ "body": "Wrong article." }))
        .await
        .assert_not_found();

    app.patch(format!("/api/v1/articles/{article_id}/comments/{comment_id}"))
        .acting_as(&commenter)
        .json(json!({ "body": "Great reporting, updated." }))
        .await
        .assert_ok()
        .assert_json_path("body", "Great reporting, updated.");

    app.post(format!("/api/v1/articles/{article_id}/reactions"))
        .acting_as(&commenter)
        .json(json!({ "kind": "useful" }))
        .await
        .assert_created();

    app.post(format!("/api/v1/articles/{article_id}/reactions"))
        .acting_as(&commenter)
        .json(json!({ "kind": "useful" }))
        .await
        .assert_status(409);

    app.delete(format!("/api/v1/articles/{article_id}/reactions/useful"))
        .acting_as(&commenter)
        .await
        .assert_status(204);

    app.delete(format!("/api/v1/articles/{article_id}/comments/{comment_id}"))
        .acting_as(&commenter)
        .await
        .assert_status(204);

    Ok(())
}

#[laravel::test]
async fn published_articles_require_sources_and_keep_correction_history(app: Application) -> laravel::Result<()> {
    let author = User::factory().with_role(UserRole::Collaborator).create().await?;
    let editor = User::factory().with_role(UserRole::Editor).create().await?;
    let article_id = create_draft_article(&app, &author, "Verified story").await?;

    app.post(format!("/api/v1/articles/{article_id}/publication"))
        .acting_as(&editor)
        .await
        .assert_status(422);

    let source_id = create_source(&app, &author).await?;
    link_source(&app, &author, article_id, source_id).await?;

    app.post(format!("/api/v1/articles/{article_id}/publication"))
        .acting_as(&editor)
        .await
        .assert_ok();

    let public = app.get(format!("/api/v1/articles/{article_id}")).await;
    public
        .assert_ok()
        .assert_json_path("article.status", "published")
        .assert_json_path("sources.0.source.url", "https://records.example.org/doc")
        .assert_json_path("sources.0.source.archived_url", "https://archive.example.org/doc");

    app.patch(format!("/api/v1/articles/{article_id}"))
        .acting_as(&editor)
        .json(json!({ "body": "Corrected body." }))
        .await
        .assert_status(422);

    app.patch(format!("/api/v1/articles/{article_id}"))
        .acting_as(&editor)
        .json(json!({
            "body": "Corrected body.",
            "change_summary": "Fixed the figure cited in the second paragraph.",
        }))
        .await
        .assert_ok();

    let history = app.get(format!("/api/v1/articles/{article_id}")).await;
    history
        .assert_ok()
        .assert_json_path("article.body", "Corrected body.")
        .assert_json_path("revisions.0.is_correction", true)
        .assert_json_path(
            "revisions.0.change_summary",
            "Fixed the figure cited in the second paragraph.",
        )
        .assert_json_path("revisions.1.is_correction", false)
        .assert_json_path("revisions.1.body", "Article body.");

    app.delete(format!(
        "/api/v1/articles/{article_id}/sources/{}",
        public.json()["sources"][0]["id"]
    ))
    .acting_as(&editor)
    .await
    .assert_status(409);

    Ok(())
}
