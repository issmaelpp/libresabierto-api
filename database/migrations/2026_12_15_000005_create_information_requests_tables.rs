use laravel::db::Transaction;
use laravel::db::col;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("information_requests", |table| {
            table.id();
            table.foreign_id("requester_id").references("users").restrict_on_delete();
            table.foreign_id("organization_id").constrained().restrict_on_delete();
            table.string("reference_code").nullable();
            table.string("subject");
            table.long_text("request_body");
            table.string("legal_basis").nullable();
            table.enumeration("status", [
                "draft",
                "submitted",
                "acknowledged",
                "partially_answered",
                "answered",
                "rejected",
                "no_response",
                "appealed",
                "closed",
            ])
                .default("draft");
            table.timestamp("submitted_at").nullable();
            table.timestamp("due_at").nullable();
            table.timestamp("answered_at").nullable();
            table.timestamp("appealed_at").nullable();
            table.string("public_url").nullable();
            table.timestamp("hidden_at").nullable();
            table.timestamps();
            table.soft_deletes();

            table.index(["status", "submitted_at"]);
            table.index(["organization_id", "status"]);
            table.index(["requester_id", "created_at"]);
        })
        .await?;

    tx.schema()
        .create("information_request_documents", |table| {
            table.id();
            table.foreign_id("information_request_id").constrained().cascade_on_delete();
            table.string("title");
            table.string("storage_path");
            table.string("mime_type").nullable();
            table.big_integer("size_bytes").nullable();
            table.timestamp("received_at").nullable();
            table.enumeration("kind", ["request", "response", "appeal", "other"]).default("other");
            table.timestamps();

            table.index(["information_request_id", "received_at"]);
        })
        .await?;

    tx.schema()
        .create("information_request_events", |table| {
            table.id();
            table.foreign_id("information_request_id").constrained().restrict_on_delete();
            table.foreign_id("created_by_id").references("users").restrict_on_delete();
            table.enumeration("kind", [
                "submitted",
                "acknowledged",
                "partially_answered",
                "answered",
                "rejected",
                "no_response",
                "deadline_extended",
                "appealed",
                "closed",
                "note",
            ]);
            table.timestamp("occurred_at");
            table.timestamp("new_due_at").nullable();
            table.text("note").nullable();
            table.timestamp("created_at").use_current();

            table.index(["information_request_id", "occurred_at"]);
            table.index("created_by_id");
            table.check(
                "information_request_events_deadline_check",
                (col("kind").eq("deadline_extended") & col("new_due_at").is_not_null())
                    | (col("kind").ne("deadline_extended") & col("new_due_at").is_null()),
            );
        })
        .await
}
