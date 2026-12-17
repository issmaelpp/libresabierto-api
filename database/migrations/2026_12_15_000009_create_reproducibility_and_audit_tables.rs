use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("datasets", |table| {
            table.foreign_id("information_request_id")
                .nullable()
                .references("information_requests")
                .null_on_delete();
            table.index("information_request_id");
        })
        .await?;

    tx.schema()
        .create("analysis_dataset_versions", |table| {
            table.id();
            table.foreign_id("analysis_id").constrained().cascade_on_delete();
            table.foreign_id("dataset_version_id").constrained().restrict_on_delete();
            table.timestamps();
            table.unique(["analysis_id", "dataset_version_id"]);
            table.index("dataset_version_id");
        })
        .await?;

    tx.schema()
        .create("analysis_surveys", |table| {
            table.id();
            table.foreign_id("analysis_id").constrained().cascade_on_delete();
            table.foreign_id("survey_id").constrained().cascade_on_delete();
            table.timestamp("data_cutoff_at");
            table.timestamps();
            table.unique(["analysis_id", "survey_id"]);
            table.index("survey_id");
        })
        .await?;

    tx.schema()
        .create("claim_source", |table| {
            table.id();
            table.foreign_id("claim_id").references("analysis_claims").cascade_on_delete();
            table.foreign_id("source_id").constrained().restrict_on_delete();
            table.enumeration("stance", ["supports", "contradicts", "context"]);
            table.text("excerpt").nullable();
            table.timestamps();
            table.unique(["claim_id", "source_id"]);
            table.index("source_id");
        })
        .await?;

    tx.schema()
        .create("claim_reviews", |table| {
            table.id();
            table.foreign_id("claim_id").references("analysis_claims").cascade_on_delete();
            table.foreign_id("user_id").references("users").restrict_on_delete();
            table.enumeration("verdict", ["agree", "disagree", "needs_evidence"]);
            table.text("comment").nullable();
            table.timestamps();
            table.unique(["claim_id", "user_id"]);
            table.index("user_id");
        })
        .await?;

    tx.schema()
        .create("reputation_events", |table| {
            table.id();
            table.foreign_id("user_id").references("users").restrict_on_delete();
            table.integer("points");
            table.enumeration("reason", [
                "article_published",
                "dataset_published",
                "analysis_published",
                "claim_confirmed",
                "report_upheld",
                "manual_adjustment",
                "other",
            ]);
            table.string("reference_type").nullable();
            table.big_integer("reference_id").nullable();
            table.timestamp("created_at").use_current();

            table.index(["user_id", "created_at"]);
        })
        .await?;

    tx.query(
        r#"
        CREATE TRIGGER information_request_events_append_only
        BEFORE UPDATE OR DELETE ON information_request_events
        FOR EACH ROW EXECUTE FUNCTION prevent_audit_record_mutation()
        "#,
    )
    .statement()
    .await?;

    tx.query(
        r#"
        CREATE TRIGGER reputation_events_append_only
        BEFORE UPDATE OR DELETE ON reputation_events
        FOR EACH ROW EXECUTE FUNCTION prevent_audit_record_mutation()
        "#,
    )
    .statement()
    .await?;

    Ok(())
}
