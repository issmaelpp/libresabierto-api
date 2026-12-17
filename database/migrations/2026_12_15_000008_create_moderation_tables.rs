use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("reports", |table| {
            table.id();
            table.foreign_id("reporter_id").references("users").restrict_on_delete();
            table.foreign_id("resolved_by_id").nullable().references("users").null_on_delete();
            table.enumeration("target_type", [
                "article",
                "article_comment",
                "analysis",
                "analysis_comment",
                "analysis_claim",
                "dataset",
                "survey",
                "information_request",
                "user",
            ]);
            table.big_integer("target_id");
            table.enumeration("reason", ["spam", "misinformation", "harassment", "privacy", "copyright", "off_topic", "other"])
                .default("other");
            table.text("details").nullable();
            table.enumeration("status", ["pending", "reviewing", "resolved", "dismissed"])
                .default("pending");
            table.timestamp("resolved_at").nullable();
            table.timestamps();

            table.index(["status", "created_at"]);
            table.index(["target_type", "target_id"]);
            table.index("resolved_by_id");
            table.unique(["reporter_id", "target_type", "target_id"]);
        })
        .await?;

    tx.schema()
        .create("moderation_actions", |table| {
            table.id();
            table.foreign_id("moderator_id").references("users").restrict_on_delete();
            table.foreign_id("report_id").nullable().references("reports").restrict_on_delete();
            table.enumeration("target_type", [
                "article",
                "article_comment",
                "analysis",
                "analysis_comment",
                "analysis_claim",
                "dataset",
                "survey",
                "information_request",
                "user",
            ]);
            table.big_integer("target_id");
            table.enumeration("action_type", [
                "warn",
                "hide",
                "restore",
                "suspend_user",
                "unsuspend_user",
                "dismiss_report",
            ]);
            table.text("reason").nullable();
            table.timestamp("created_at").use_current();

            table.index(["moderator_id", "created_at"]);
            table.index(["target_type", "target_id"]);
            table.index("report_id");
        })
        .await?;

    tx.query(r#"
        CREATE OR REPLACE FUNCTION prevent_audit_record_mutation()
        RETURNS trigger
        LANGUAGE plpgsql
        AS $$
        BEGIN
            RAISE EXCEPTION 'Rows in % are append-only', TG_TABLE_NAME
                USING ERRCODE = 'integrity_constraint_violation';
        END;
        $$
    "#)
    .statement()
    .await?;

    tx.query(
        r#"
        CREATE TRIGGER moderation_actions_append_only
        BEFORE UPDATE OR DELETE ON moderation_actions
        FOR EACH ROW EXECUTE FUNCTION prevent_audit_record_mutation()
        "#,
    )
    .statement()
    .await?;

    Ok(())
}
