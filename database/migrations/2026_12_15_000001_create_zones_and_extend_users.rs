use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("zones", |table| {
            table.id();
            table.string("name");
            table.string("slug");
            table.enumeration("kind", ["city", "neighborhood", "rural_area", "other"]).default("other");
            table.foreign_id("parent_id").nullable().references("zones").restrict_on_delete();
            table.text("description").nullable();
            table.timestamps();
            table.soft_deletes();

            table.index(["name", "deleted_at"]);
            table.index("parent_id");
        })
        .await?;

    tx.schema()
        .alter("users", |table| {
            // Anonymization replaces public identity fields but preserves the user row and created content.
            table.string("username").unique();
            table.text("bio").nullable();
            table.enumeration("role", ["citizen", "collaborator", "editor", "moderator", "admin"])
                .default("citizen");
            table.foreign_id("zone_id")
                .nullable()
                .references("zones")
                .null_on_delete();
            table.big_integer("reputation_points").default(0);
            table.timestamp("suspended_at").nullable();
            table.timestamp("anonymized_at").nullable();
            table.soft_deletes();

            table.index(["role", "zone_id"]);
            table.index("zone_id");
        })
        .await?;

    tx.query(
        "CREATE UNIQUE INDEX zones_slug_active_unique ON zones (slug) WHERE deleted_at IS NULL",
    )
    .statement()
    .await?;

    Ok(())
}
