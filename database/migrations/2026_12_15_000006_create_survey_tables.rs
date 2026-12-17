use laravel::db::col;
use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("surveys", |table| {
            table.id();
            table.foreign_id("creator_id").references("users").restrict_on_delete();
            table.foreign_id("zone_id").nullable().references("zones").null_on_delete();
            table.string("title");
            table.string("slug");
            table.text("description").nullable();
            table.enumeration("status", ["draft", "open", "closed", "archived"]).default("draft");
            table.enumeration("response_mode", ["anonymous", "identified"]).default("anonymous");
            table.enumeration("results_visibility", ["public", "after_close", "private"]).default("after_close");
            table.timestamp("starts_at").nullable();
            table.timestamp("ends_at").nullable();
            table.timestamp("hidden_at").nullable();
            table.timestamps();
            table.soft_deletes();

            table.index(["status", "starts_at", "ends_at"]);
            table.index(["zone_id", "status"]);
            table.index("creator_id");
        })
        .await?;

    tx.query(
        "CREATE UNIQUE INDEX surveys_slug_active_unique ON surveys (slug) WHERE deleted_at IS NULL",
    )
    .statement()
    .await?;

    tx.schema()
        .create("survey_questions", |table| {
            table.id();
            table.foreign_id("survey_id").constrained().cascade_on_delete();
            table.text("prompt");
            table.text("help_text").nullable();
            table.enumeration("question_type", [
                "text",
                "textarea",
                "number",
                "boolean",
                "single_choice",
                "multiple_choice",
                "date",
                "rating",
                "zone",
            ]);
            table.boolean("required").default(false);
            table.integer("position").default(0);
            table.integer("scale_min").nullable();
            table.integer("scale_max").nullable();
            table.timestamps();

            table.index(["survey_id", "position"]);
        })
        .await?;

    tx.schema()
        .create("survey_options", |table| {
            table.id();
            table.foreign_id("question_id").references("survey_questions").cascade_on_delete();
            table.string("label");
            table.string("value").nullable();
            table.integer("position").default(0);
            table.timestamps();

            table.index(["question_id", "position"]);
        })
        .await?;

    tx.schema()
        .create("survey_submissions", |table| {
            table.id();
            table.foreign_id("survey_id").constrained().cascade_on_delete();
            table.foreign_id("user_id").nullable().references("users").restrict_on_delete();
            table.string("participant_hash").length(64).nullable();
            // Anonymous submissions store only the HMAC result. The HMAC input combines survey and authenticated user identifiers.
            // The server secret must remain outside the database and backups, and submitted_on is a UTC calendar date.
            table.date("submitted_on").nullable();

            table.unique(["survey_id", "user_id"]);
            table.unique(["survey_id", "participant_hash"]);
            table.index(["survey_id", "submitted_on"]);
            table.index("user_id");
            table.check(
                "survey_submissions_identity_check",
                (col("user_id").is_not_null() & col("participant_hash").is_null())
                    | (col("user_id").is_null() & col("participant_hash").is_not_null()),
            );
        })
        .await?;

    tx.schema()
        .create("survey_answers", |table| {
            table.id();
            table.foreign_id("submission_id").references("survey_submissions").cascade_on_delete();
            table.foreign_id("question_id").references("survey_questions").cascade_on_delete();
            table.foreign_id("option_id").nullable().references("survey_options").restrict_on_delete();
            table.foreign_id("zone_id").nullable().references("zones").restrict_on_delete();
            table.text("value_text").nullable();
            table.decimal("value_number", 20, 6).nullable();
            table.boolean("value_boolean").nullable();
            table.date("value_date").nullable();

            table.unique(["submission_id", "question_id", "option_id"]);
            table.index(["question_id", "option_id"]);
            table.index("zone_id");
        })
        .await?;

    tx.query(
        "CREATE UNIQUE INDEX survey_answers_submission_question_optionless_unique ON survey_answers (submission_id, question_id) WHERE option_id IS NULL",
    )
    .statement()
    .await?;

    Ok(())
}
