use app::models::{SurveySubmission, User, UserRole};
use laravel::testing::prelude::*;

async fn create_survey(
    app: &Application,
    creator: &User,
    title: &str,
    mode: &str,
    visibility: &str,
) -> laravel::Result<u64> {
    let response = app
        .post("/api/v1/surveys")
        .acting_as(creator)
        .json(json!({
            "title": title,
            "response_mode": mode,
            "results_visibility": visibility,
        }))
        .await;
    response.assert_created().assert_json_path("status", "draft");

    Ok(response.json()["id"].as_u64().expect("survey ID"))
}

async fn add_choice_question(app: &Application, creator: &User, survey_id: u64) -> laravel::Result<(u64, u64)> {
    let response = app
        .post(format!("/api/v1/surveys/{survey_id}/questions"))
        .acting_as(creator)
        .json(json!({
            "prompt": "Do you agree?",
            "question_type": "single_choice",
            "required": true,
            "options": [{ "label": "Yes" }, { "label": "No" }],
        }))
        .await;
    response.assert_created();

    let question_id = response.json()["question"]["id"].as_u64().expect("question ID");
    let option_id = response.json()["options"][0]["id"].as_u64().expect("option ID");

    Ok((question_id, option_id))
}

#[laravel::test]
async fn anonymous_surveys_hash_participants_and_suppress_small_cells(app: Application) -> laravel::Result<()> {
    let creator = User::factory().with_role(UserRole::Collaborator).create().await?;
    let citizen = User::factory().create().await?;
    let unverified = User::factory().unverified().create().await?;

    app.post("/api/v1/surveys")
        .acting_as(&citizen)
        .json(json!({ "title": "Citizen survey" }))
        .await
        .assert_forbidden();

    let empty_id = create_survey(&app, &creator, "Empty survey", "anonymous", "public").await?;
    app.post(format!("/api/v1/surveys/{empty_id}/open"))
        .acting_as(&creator)
        .await
        .assert_status(409);

    let survey_id = create_survey(&app, &creator, "Agree survey", "anonymous", "public").await?;
    let (question_id, option_id) = add_choice_question(&app, &creator, survey_id).await?;

    app.post(format!("/api/v1/surveys/{survey_id}/close"))
        .acting_as(&creator)
        .await
        .assert_status(409);

    app.post(format!("/api/v1/surveys/{survey_id}/open"))
        .acting_as(&creator)
        .await
        .assert_ok()
        .assert_json_path("status", "open");

    app.post(format!("/api/v1/surveys/{survey_id}/submissions"))
        .acting_as(&unverified)
        .json(json!({ "answers": [{ "question_id": question_id, "option_id": option_id }] }))
        .await
        .assert_forbidden();

    app.post(format!("/api/v1/surveys/{survey_id}/submissions"))
        .acting_as(&citizen)
        .json(json!({ "answers": [{ "question_id": question_id, "option_id": option_id }] }))
        .await
        .assert_created()
        .assert_json_path("submitted", true);

    let submission = SurveySubmission::first_where(SurveySubmission::survey_id.eq(survey_id))
        .await?
        .expect("submission stored");
    assert!(submission.user_id.is_none(), "anonymous responses store no user id");
    assert_eq!(
        submission.participant_hash.as_ref().expect("participant hash").len(),
        64
    );

    app.post(format!("/api/v1/surveys/{survey_id}/submissions"))
        .acting_as(&citizen)
        .json(json!({ "answers": [{ "question_id": question_id, "option_id": option_id }] }))
        .await
        .assert_status(409);

    app.post(format!("/api/v1/surveys/{survey_id}/questions"))
        .acting_as(&creator)
        .json(json!({ "prompt": "Late question?", "question_type": "text" }))
        .await
        .assert_status(409);

    app.patch(format!("/api/v1/surveys/{survey_id}"))
        .acting_as(&creator)
        .json(json!({ "results_visibility": "private" }))
        .await
        .assert_status(409);

    app.get(format!("/api/v1/surveys/{survey_id}/results"))
        .await
        .assert_ok()
        .assert_json_path("total_submissions_suppressed", true)
        .assert_json_path("questions.0.cells.0.suppressed", true)
        .assert_json_path("questions.0.cells.0.count", serde_json::Value::Null);

    Ok(())
}

#[laravel::test]
async fn identified_surveys_store_the_respondent_and_private_results_stay_private(
    app: Application,
) -> laravel::Result<()> {
    let creator = User::factory().with_role(UserRole::Collaborator).create().await?;
    let respondent = User::factory().create().await?;

    let survey_id = create_survey(&app, &creator, "Named survey", "identified", "private").await?;
    let (question_id, option_id) = add_choice_question(&app, &creator, survey_id).await?;

    app.post(format!("/api/v1/surveys/{survey_id}/open"))
        .acting_as(&creator)
        .await
        .assert_ok();

    app.get(format!("/api/v1/surveys/{survey_id}/results"))
        .await
        .assert_forbidden();

    app.post(format!("/api/v1/surveys/{survey_id}/submissions"))
        .acting_as(&respondent)
        .json(json!({ "answers": [{ "question_id": question_id, "option_id": option_id }] }))
        .await
        .assert_created();

    let submission = SurveySubmission::first_where(SurveySubmission::survey_id.eq(survey_id))
        .await?
        .expect("submission stored");
    assert_eq!(submission.user_id, Some(respondent.id));
    assert!(submission.participant_hash.is_none());

    let login = app
        .post("/api/v1/login")
        .json(json!({ "email": creator.email, "password": "password" }))
        .await;
    login.assert_ok();
    let creator_token = login.json()["token"].as_str().expect("creator token").to_owned();

    app.get(format!("/api/v1/surveys/{survey_id}/results"))
        .token(&creator_token)
        .await
        .assert_ok();

    Ok(())
}

#[laravel::test]
async fn archived_survey_cannot_be_reopened_or_receive_submissions(app: Application) -> laravel::Result<()> {
    let creator = User::factory().with_role(UserRole::Collaborator).create().await?;
    let citizen = User::factory().create().await?;

    let survey_id = create_survey(&app, &creator, "To be archived", "identified", "public").await?;
    let (question_id, option_id) = add_choice_question(&app, &creator, survey_id).await?;

    app.post(format!("/api/v1/surveys/{survey_id}/open"))
        .acting_as(&creator)
        .await
        .assert_ok()
        .assert_json_path("status", "open");

    app.post(format!("/api/v1/surveys/{survey_id}/archive"))
        .acting_as(&creator)
        .await
        .assert_ok()
        .assert_json_path("status", "archived");

    // An archived survey cannot be reopened.
    app.post(format!("/api/v1/surveys/{survey_id}/open"))
        .acting_as(&creator)
        .await
        .assert_status(409);

    // An archived survey cannot receive submissions.
    app.post(format!("/api/v1/surveys/{survey_id}/submissions"))
        .acting_as(&citizen)
        .json(json!({ "answers": [{ "question_id": question_id, "option_id": option_id }] }))
        .await
        .assert_status(403);

    Ok(())
}

#[laravel::test]
async fn survey_ends_at_must_be_after_starts_at(app: Application) -> laravel::Result<()> {
    let creator = User::factory().with_role(UserRole::Collaborator).create().await?;

    let survey_id = create_survey(&app, &creator, "Timed survey", "identified", "public").await?;

    // ends_at before starts_at is rejected.
    app.patch(format!("/api/v1/surveys/{survey_id}"))
        .acting_as(&creator)
        .json(json!({
            "starts_at": "2026-12-10T10:00:00Z",
            "ends_at": "2026-12-09T10:00:00Z",
        }))
        .await
        .assert_status(422);

    // ends_at equal to starts_at is rejected.
    app.patch(format!("/api/v1/surveys/{survey_id}"))
        .acting_as(&creator)
        .json(json!({
            "starts_at": "2026-12-10T10:00:00Z",
            "ends_at": "2026-12-10T10:00:00Z",
        }))
        .await
        .assert_status(422);

    // A valid range is accepted.
    app.patch(format!("/api/v1/surveys/{survey_id}"))
        .acting_as(&creator)
        .json(json!({
            "starts_at": "2026-12-10T10:00:00Z",
            "ends_at": "2026-12-11T10:00:00Z",
        }))
        .await
        .assert_ok()
        .assert_json_path("starts_at", "2026-12-10T10:00:00Z")
        .assert_json_path("ends_at", "2026-12-11T10:00:00Z");

    Ok(())
}

#[laravel::test]
async fn survey_results_respect_data_cutoff(app: Application) -> laravel::Result<()> {
    let creator = User::factory().with_role(UserRole::Collaborator).create().await?;

    let survey_id = create_survey(&app, &creator, "Cutoff survey", "identified", "public").await?;
    let (question_id, option_id) = add_choice_question(&app, &creator, survey_id).await?;

    app.post(format!("/api/v1/surveys/{survey_id}/open"))
        .acting_as(&creator)
        .await
        .assert_ok();

    // Five distinct submitters so the cell count reaches the suppression threshold.
    for _ in 0..5u64 {
        let submitter = User::factory().create().await?;
        app.post(format!("/api/v1/surveys/{survey_id}/submissions"))
            .acting_as(&submitter)
            .json(json!({ "answers": [{ "question_id": question_id, "option_id": option_id }] }))
            .await
            .assert_created();
    }

    // No cutoff: all five submissions counted.
    app.get(format!("/api/v1/surveys/{survey_id}/results"))
        .await
        .assert_ok()
        .assert_json_path("total_submissions", 5)
        .assert_json_path("data_cutoff_at", serde_json::Value::Null);

    // A cutoff in the future includes all submissions.
    app.get(format!(
        "/api/v1/surveys/{survey_id}/results?data_cutoff_at=2026-12-24T23:59:59Z"
    ))
    .await
    .assert_ok()
    .assert_json_path("total_submissions", 5)
    .assert_json_path("data_cutoff_at", "2026-12-24T23:59:59Z");

    // A cutoff in the past excludes every submission (suppressed).
    app.get(format!(
        "/api/v1/surveys/{survey_id}/results?data_cutoff_at=2026-01-01T00:00:00Z"
    ))
    .await
    .assert_ok()
    .assert_json_path("total_submissions", serde_json::Value::Null)
    .assert_json_path("data_cutoff_at", "2026-01-01T00:00:00Z");

    Ok(())
}
