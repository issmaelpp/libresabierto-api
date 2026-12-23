use app::models::{AnalysisClaim, Source, SourceKind, User, UserRole};
use laravel::model::create;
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

#[laravel::test]
async fn analyses_link_reproducible_data_and_expose_claim_evidence_and_reviews(
    app: Application,
) -> laravel::Result<()> {
    let author = User::factory().with_role(UserRole::Collaborator).create().await?;
    let reviewer = User::factory().with_role(UserRole::Collaborator).create().await?;
    let outsider = User::factory().create().await?;
    let mut respondents = Vec::new();
    for _ in 0..7 {
        respondents.push(User::factory().create().await?);
    }

    let survey = app
        .post("/api/v1/surveys")
        .acting_as(&author)
        .json(json!({
            "title": "Survey cut",
            "response_mode": "anonymous",
            "results_visibility": "public",
        }))
        .await;
    survey.assert_created();
    let survey_id = survey.json()["id"].as_u64().expect("survey ID");

    let question = app
        .post(format!("/api/v1/surveys/{survey_id}/questions"))
        .acting_as(&author)
        .json(json!({
            "prompt": "Do you agree?",
            "question_type": "single_choice",
            "required": true,
            "options": [{ "label": "Yes" }, { "label": "No" }],
        }))
        .await;
    question.assert_created();
    let question_id = question.json()["question"]["id"].as_u64().expect("question ID");
    let option_id = question.json()["options"][0]["id"].as_u64().expect("option ID");

    app.post(format!("/api/v1/surveys/{survey_id}/open"))
        .acting_as(&author)
        .await
        .assert_ok();

    for respondent in &respondents[..5] {
        app.post(format!("/api/v1/surveys/{survey_id}/submissions"))
            .acting_as(respondent)
            .json(json!({ "answers": [{ "question_id": question_id, "option_id": option_id }] }))
            .await
            .assert_created();
    }
    let cutoff = laravel::now().timestamp();
    app.travel(1.days());
    for respondent in &respondents[5..] {
        app.post(format!("/api/v1/surveys/{survey_id}/submissions"))
            .acting_as(respondent)
            .json(json!({ "answers": [{ "question_id": question_id, "option_id": option_id }] }))
            .await
            .assert_created();
    }

    let dataset = app
        .post("/api/v1/datasets")
        .acting_as(&author)
        .json(json!({ "title": "Budget data" }))
        .await;
    dataset.assert_created();
    let dataset_id = dataset.json()["id"].as_u64().expect("dataset ID");
    let version = app
        .post(format!("/api/v1/datasets/{dataset_id}/versions"))
        .acting_as(&author)
        .json(json!({ "version_label": "2026-01" }))
        .await;
    version.assert_created();
    let version_id = version.json()["id"].as_u64().expect("version ID");
    let checksum = format!("sha256:{}", "a".repeat(64));
    app.post(format!("/api/v1/datasets/{dataset_id}/versions/{version_id}/resources"))
        .acting_as(&author)
        .json(json!({
            "name": "CSV",
            "download_url": "https://example.com/budget.csv",
            "checksum": checksum,
        }))
        .await
        .assert_created();
    app.post(format!("/api/v1/datasets/{dataset_id}/publication"))
        .acting_as(&author)
        .await
        .assert_ok();

    let source = create!(Source {
        created_by_id: author.id,
        organization_id: None::<u64>,
        title: "Official budget source",
        publisher: None::<&str>,
        url: Some("https://example.com/source"),
        archived_url: None::<&str>,
        storage_path: None::<&str>,
        kind: SourceKind::Official,
        description: None::<&str>,
        published_at: None::<laravel::time::Timestamp>,
        retrieved_at: None::<laravel::time::Timestamp>,
    })
    .await?;
    let source_id = source.id;
    let second_source = create!(Source {
        created_by_id: author.id,
        organization_id: None::<u64>,
        title: "Archived budget source",
        publisher: None::<&str>,
        url: Some("https://example.com/source-archive"),
        archived_url: None::<&str>,
        storage_path: None::<&str>,
        kind: SourceKind::Official,
        description: None::<&str>,
        published_at: None::<laravel::time::Timestamp>,
        retrieved_at: None::<laravel::time::Timestamp>,
    })
    .await?;
    let second_source_id = second_source.id;

    let analysis = app
        .post("/api/v1/analyses")
        .acting_as(&author)
        .json(json!({ "title": "Budget analysis" }))
        .await;
    analysis.assert_created();
    let analysis_id = analysis.json()["id"].as_u64().expect("analysis ID");
    app.post(format!("/api/v1/analyses/{analysis_id}/open"))
        .acting_as(&author)
        .await
        .assert_ok();

    app.post(format!("/api/v1/analyses/{analysis_id}/dataset-versions"))
        .acting_as(&outsider)
        .json(json!({ "dataset_version_id": version_id }))
        .await
        .assert_forbidden();

    let dataset_link = app
        .post(format!("/api/v1/analyses/{analysis_id}/dataset-versions"))
        .acting_as(&author)
        .json(json!({ "dataset_version_id": version_id }))
        .await;
    dataset_link.assert_created();
    let dataset_link_id = dataset_link.json()["id"].as_u64().expect("dataset link ID");
    app.post(format!("/api/v1/analyses/{analysis_id}/dataset-versions"))
        .acting_as(&author)
        .json(json!({ "dataset_version_id": version_id }))
        .await
        .assert_status(409);

    let survey_link = app
        .post(format!("/api/v1/analyses/{analysis_id}/surveys"))
        .acting_as(&author)
        .json(json!({ "survey_id": survey_id, "data_cutoff_at": cutoff }))
        .await;
    survey_link.assert_created();
    let survey_link_id = survey_link.json()["id"].as_u64().expect("survey link ID");
    let stored_cutoff = survey_link.json()["data_cutoff_at"]
        .as_str()
        .expect("stored cutoff")
        .to_owned();
    app.post(format!("/api/v1/analyses/{analysis_id}/surveys"))
        .acting_as(&author)
        .json(json!({ "survey_id": survey_id, "data_cutoff_at": cutoff }))
        .await
        .assert_status(409);

    let claim = app
        .post(format!("/api/v1/analyses/{analysis_id}/claims"))
        .acting_as(&author)
        .json(json!({ "kind": "hypothesis", "body": "Spending grew." }))
        .await;
    claim.assert_created();
    let claim_id = claim.json()["id"].as_u64().expect("claim ID");

    let evidence = app
        .post(format!("/api/v1/analyses/{analysis_id}/claims/{claim_id}/sources"))
        .acting_as(&author)
        .json(json!({
            "source_id": source_id,
            "stance": "supports",
            "excerpt": "Page 4.",
        }))
        .await;
    evidence.assert_created();
    let evidence_id = evidence.json()["id"].as_u64().expect("evidence ID");
    app.post(format!("/api/v1/analyses/{analysis_id}/claims/{claim_id}/sources"))
        .acting_as(&author)
        .json(json!({ "source_id": source_id, "stance": "supports" }))
        .await
        .assert_status(409);

    app.post(format!("/api/v1/analyses/{analysis_id}/claims/{claim_id}/reviews"))
        .acting_as(&reviewer)
        .json(json!({ "verdict": "agree", "comment": "Evidence supports this." }))
        .await
        .assert_created();

    app.post(format!("/api/v1/analyses/{analysis_id}/claims/{claim_id}/sources"))
        .acting_as(&reviewer)
        .json(json!({
            "source_id": second_source_id,
            "stance": "context",
        }))
        .await
        .assert_created();

    let detail = app.get(format!("/api/v1/analyses/{analysis_id}")).await;
    detail
        .assert_ok()
        .assert_json_path("dataset_versions.0.id", dataset_link_id)
        .assert_json_path("dataset_versions.0.version.id", version_id)
        .assert_json_path("dataset_versions.0.version.sealed", true)
        .assert_json_path("dataset_versions.0.version.resources.0.checksum", checksum)
        .assert_json_path("surveys.0.id", survey_link_id)
        .assert_json_path("surveys.0.data_cutoff_at", stored_cutoff.clone());
    let body = detail.json();
    assert_eq!(body["claims"][0]["sources"].as_array().expect("sources").len(), 2);
    let stored_evidence = body["claims"][0]["sources"]
        .as_array()
        .expect("sources")
        .iter()
        .find(|item| item["id"] == evidence_id)
        .expect("evidence visible");
    assert_eq!(stored_evidence["source"]["title"], "Official budget source");
    assert_eq!(stored_evidence["excerpt"], "Page 4.");
    assert_eq!(body["claims"][0]["reviews"][0]["verdict"], "agree");

    app.delete(format!(
        "/api/v1/analyses/{analysis_id}/claims/{claim_id}/sources/{evidence_id}"
    ))
    .acting_as(&outsider)
    .await
    .assert_forbidden();
    app.delete(format!(
        "/api/v1/analyses/{analysis_id}/claims/{claim_id}/sources/{evidence_id}"
    ))
    .acting_as(&author)
    .await
    .assert_no_content();
    app.delete(format!(
        "/api/v1/analyses/{analysis_id}/dataset-versions/{dataset_link_id}"
    ))
    .acting_as(&author)
    .await
    .assert_no_content();
    app.delete(format!("/api/v1/analyses/{analysis_id}/surveys/{survey_link_id}"))
        .acting_as(&author)
        .await
        .assert_no_content();

    app.get(format!("/api/v1/analyses/{analysis_id}"))
        .await
        .assert_ok()
        .assert_json_path("dataset_versions", json!([]))
        .assert_json_path("surveys", json!([]));

    Ok(())
}
