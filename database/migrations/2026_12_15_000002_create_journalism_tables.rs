use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("media", |table| {
            table.id();
            table.foreign_id("uploader_id").references("users").restrict_on_delete();
            table.string("storage_path");
            table.string("mime_type");
            table.big_integer("size_bytes").nullable();
            table.text("alt_text").nullable();
            table.string("checksum").nullable();
            table.timestamps();
            table.soft_deletes();

            table.index("uploader_id");
        })
        .await?;

    tx.schema()
        .create("categories", |table| {
            table.id();
            table.string("name");
            table.string("slug");
            table.text("description").nullable();
            table.timestamps();
            table.soft_deletes();
        })
        .await?;

    tx.query(
        "CREATE UNIQUE INDEX categories_slug_active_unique ON categories (slug) WHERE deleted_at IS NULL",
    )
    .statement()
    .await?;

    tx.schema()
        .create("tags", |table| {
            table.id();
            table.string("name");
            table.string("slug").unique();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("articles", |table| {
            table.id();
            table.foreign_id("author_id").references("users").restrict_on_delete();
            table.foreign_id("editor_id").nullable().references("users").null_on_delete();
            table.foreign_id("category_id").nullable().references("categories").null_on_delete();
            table.foreign_id("cover_media_id").nullable().references("media").null_on_delete();
            table.string("title");
            table.string("slug");
            table.text("excerpt").nullable();
            table.long_text("body");
            table.enumeration("kind", ["news", "chronicle", "opinion", "fact_check", "investigation"])
                .default("news");
            table.enumeration("status", ["draft", "in_review", "published", "archived"])
                .default("draft");
            table.timestamp("published_at").nullable();
            table.timestamp("hidden_at").nullable();
            table.timestamps();
            table.soft_deletes();

            table.index(["status", "published_at"]);
            table.index(["author_id", "status"]);
            table.index(["category_id", "published_at"]);
            table.index("editor_id");
            table.index("cover_media_id");
        })
        .await?;

    tx.query(
        "CREATE UNIQUE INDEX articles_slug_active_unique ON articles (slug) WHERE deleted_at IS NULL",
    )
    .statement()
    .await?;

    tx.schema()
        .create("article_revisions", |table| {
            table.id();
            table.foreign_id("article_id").constrained().cascade_on_delete();
            table.foreign_id("editor_id").references("users").restrict_on_delete();
            table.string("title");
            table.long_text("body");
            table.text("change_summary").nullable();
            table.boolean("is_correction").default(false);
            table.timestamps();

            table.index(["article_id", "created_at"]);
            table.index("editor_id");
        })
        .await?;

    tx.schema()
        .create("article_tag", |table| {
            table.id();
            table.foreign_id("article_id").constrained().cascade_on_delete();
            table.foreign_id("tag_id").constrained().cascade_on_delete();
            table.unique(["article_id", "tag_id"]);
            table.timestamps();
            table.index("tag_id");
        })
        .await?;

    tx.schema()
        .create("article_comments", |table| {
            table.id();
            table.foreign_id("article_id").constrained().cascade_on_delete();
            table.foreign_id("user_id").references("users").restrict_on_delete();
            table.foreign_id("parent_id").nullable().references("article_comments").cascade_on_delete();
            table.text("body");
            table.timestamp("hidden_at").nullable();
            table.timestamps();
            table.soft_deletes();

            table.index(["article_id", "created_at"]);
            table.index(["parent_id", "created_at"]);
            table.index("user_id");
        })
        .await?;

    tx.schema()
        .create("article_reactions", |table| {
            table.id();
            table.foreign_id("article_id").constrained().cascade_on_delete();
            table.foreign_id("user_id").references("users").restrict_on_delete();
            table.enumeration("kind", ["useful", "important"]);
            table.timestamps();
            table.unique(["article_id", "user_id", "kind"]);
            table.index("user_id");
        })
        .await
}
