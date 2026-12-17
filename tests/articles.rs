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

async fn published_article(app: &Application, author: &User, editor: &User, title: &str) -> laravel::Result<u64> {
    let article_id = create_draft_article(app, author, title).await?;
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
