use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("dataset_versions", |table| {
            table.foreign_id("previous_version_id")
                .nullable()
                .references("dataset_versions")
                .restrict_on_delete();
            table.index("previous_version_id");
        })
        .await
}
