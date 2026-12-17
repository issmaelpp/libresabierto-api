use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("analyses", |table| {
            table.id();
            table.foreign_id("author_id").references("users").restrict_on_delete();
            table.foreign_id("zone_id").nullable().references("zones").null_on_delete();
            table.string("title");
            table.string("slug");
            table.text("summary").nullable();
            table.long_text("body").nullable();
            table.enumeration("status", ["draft", "open", "published", "archived"]).default("draft");
            table.timestamp("published_at").nullable();
            table.timestamp("hidden_at").nullable();
            table.timestamps();
            table.soft_deletes();

            table.index(["status", "published_at"]);
            table.index("author_id");
            table.index("zone_id");
        })
        .await?;

    tx.query(
        "CREATE UNIQUE INDEX analyses_slug_active_unique ON analyses (slug) WHERE deleted_at IS NULL",
    )
    .statement()
    .await?;

    tx.schema()
        .create("analysis_claims", |table| {
            table.id();
            table.foreign_id("analysis_id").constrained().cascade_on_delete();
            table.foreign_id("author_id").references("users").restrict_on_delete();
            table.enumeration("kind", ["hypothesis", "conclusion"]);
            table.string("title").nullable();
            table.text("body");
            table.enumeration("status", ["proposed", "confirmed", "disputed", "rejected"]).default("proposed");
            table.timestamp("hidden_at").nullable();
            table.timestamp("locked_at").nullable();
            table.timestamps();
            table.soft_deletes();

            table.index(["analysis_id", "kind", "status"]);
            table.index("author_id");
        })
        .await?;

    tx.schema()
        .create("analysis_visualizations", |table| {
            table.id();
            table.foreign_id("analysis_id").constrained().cascade_on_delete();
            table.foreign_id("dataset_version_id")
                .nullable()
                .references("dataset_versions")
                .null_on_delete();
            table.string("title");
            table.text("description").nullable();
            table.string("chart_type");
            table.json("configuration").nullable();
            table.string("source_url").nullable();
            table.timestamps();

            table.index(["analysis_id", "created_at"]);
            table.index("dataset_version_id");
        })
        .await?;

    tx.schema()
        .create("analysis_comments", |table| {
            table.id();
            table.foreign_id("analysis_id").constrained().cascade_on_delete();
            table.foreign_id("user_id").references("users").restrict_on_delete();
            table.foreign_id("parent_id").nullable().references("analysis_comments").cascade_on_delete();
            table.text("body");
            table.timestamp("hidden_at").nullable();
            table.timestamps();
            table.soft_deletes();

            table.index(["analysis_id", "created_at"]);
            table.index(["parent_id", "created_at"]);
            table.index("user_id");
        })
        .await
}
