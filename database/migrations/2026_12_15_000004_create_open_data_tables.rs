use laravel::db::Transaction;
use laravel::db::col;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("organizations", |table| {
            table.id();
            table.string("name");
            table.string("slug");
            table.enumeration("kind", ["state", "municipality", "university", "ngo", "international", "community", "other"])
                .default("other");
            table.foreign_id("parent_id").nullable().references("organizations").restrict_on_delete();
            table.string("website").nullable();
            table.text("description").nullable();
            table.timestamps();
            table.soft_deletes();

            table.index("parent_id");
        })
        .await?;

    tx.query(
        "CREATE UNIQUE INDEX organizations_slug_active_unique ON organizations (slug) WHERE deleted_at IS NULL",
    )
    .statement()
    .await?;

    tx.schema()
        .alter("sources", |table| {
            table.foreign_id("organization_id").nullable().references("organizations").null_on_delete();
            table.index("organization_id");
        })
        .await?;

    tx.schema()
        .create("licenses", |table| {
            table.id();
            table.string("name");
            table.string("spdx_id").nullable().unique();
            table.string("url").nullable();
            table.boolean("allows_commercial_use").default(true);
            table.boolean("allows_modifications").default(true);
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("datasets", |table| {
            table.id();
            table.foreign_id("owner_id").references("users").restrict_on_delete();
            table.foreign_id("organization_id").nullable().references("organizations").null_on_delete();
            table.foreign_id("license_id").nullable().references("licenses").null_on_delete();
            table.foreign_id("zone_id").nullable().references("zones").null_on_delete();
            table.foreign_id("category_id").nullable().references("categories").null_on_delete();
            table.string("title");
            table.string("slug");
            table.text("description").nullable();
            table.enumeration("status", ["draft", "published", "archived"]).default("draft");
            table.enumeration("periodicity", ["unknown", "daily", "weekly", "monthly", "quarterly", "yearly", "irregular", "static"])
                .default("unknown");
            table.enumeration("origin", ["official_publication", "information_request", "community_collected", "survey_derived", "derived", "other"])
                .default("other");
            table.string("source_url").nullable();
            table.timestamp("published_at").nullable();
            table.timestamp("hidden_at").nullable();
            table.timestamps();
            table.soft_deletes();

            table.index(["status", "published_at"]);
            table.index(["organization_id", "status"]);
            table.index(["zone_id", "status"]);
            table.index("owner_id");
            table.index("category_id");
            table.index("license_id");
        })
        .await?;

    tx.query(
        "CREATE UNIQUE INDEX datasets_slug_active_unique ON datasets (slug) WHERE deleted_at IS NULL",
    )
    .statement()
    .await?;

    tx.schema()
        .create("dataset_versions", |table| {
            table.id();
            table.foreign_id("dataset_id").constrained().cascade_on_delete();
            table.foreign_id("created_by_id").references("users").restrict_on_delete();
            table.string("version_label");
            table.text("description").nullable();
            table.timestamp("published_at").nullable();
            table.timestamps();

            table.unique(["dataset_id", "version_label"]);
            table.index(["dataset_id", "published_at"]);
            table.index("created_by_id");
        })
        .await?;

    tx.schema()
        .create("dataset_resources", |table| {
            table.id();
            table.foreign_id("dataset_version_id").references("dataset_versions").cascade_on_delete();
            table.string("name");
            table.text("description").nullable();
            table.enumeration("format", ["csv", "json", "xlsx", "pdf", "geojson", "xml", "other"])
                .default("other");
            table.string("mime_type").nullable();
            table.string("storage_path").nullable();
            table.string("download_url").nullable();
            table.big_integer("size_bytes").nullable();
            table.string("checksum").nullable();
            table.timestamps();

            table.index(["dataset_version_id", "format"]);
            table.check(
                "dataset_resources_location_check",
                col("storage_path").is_not_null() | col("download_url").is_not_null(),
            );
        })
        .await?;

    tx.schema()
        .create("dataset_tag", |table| {
            table.id();
            table.foreign_id("dataset_id").constrained().cascade_on_delete();
            table.foreign_id("tag_id").constrained().cascade_on_delete();
            table.unique(["dataset_id", "tag_id"]);
            table.timestamps();

            table.index("tag_id");
        })
        .await
}
