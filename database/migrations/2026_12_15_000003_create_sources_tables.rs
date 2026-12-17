use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("sources", |table| {
            table.id();
            table.foreign_id("created_by_id").references("users").restrict_on_delete();
            table.string("title");
            table.string("publisher").nullable();
            table.string("url").nullable();
            table.string("archived_url").nullable();
            table.string("storage_path").nullable();
            table.enumeration("kind", [
                "official",
                "official_document",
                "news_media",
                "academic",
                "citizen_record",
                "dataset",
                "other",
            ]);
            table.text("description").nullable();
            table.timestamp("published_at").nullable();
            table.timestamp("retrieved_at").nullable();
            table.timestamps();
            table.soft_deletes();

            table.index(["kind", "published_at"]);
            table.index("created_by_id");
        })
        .await?;

    tx.schema()
        .create("article_source", |table| {
            table.id();
            table.foreign_id("article_id").constrained().cascade_on_delete();
            table.foreign_id("source_id").constrained().restrict_on_delete();
            table.text("note").nullable();
            table.timestamps();
            table.unique(["article_id", "source_id"]);

            table.index("source_id");
        })
        .await
}
