use laravel::model::{BelongsTo, HasMany, model};
use laravel::time::Timestamp;

use crate::models::{Dataset, DatasetResource, User};

#[model]
pub struct DatasetVersion {
    pub id: u64,
    pub dataset_id: u64,
    pub created_by_id: u64,
    pub version_label: String,
    pub description: Option<String>,
    pub published_at: Option<Timestamp>,
    pub previous_version_id: Option<u64>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub dataset: BelongsTo<Dataset>,
    #[belongs_to]
    pub created_by: BelongsTo<User>,
    #[belongs_to]
    pub previous_version: BelongsTo<Option<DatasetVersion>>,
    #[has_many(foreign_key = "previous_version_id")]
    pub next_versions: HasMany<DatasetVersion>,
    #[has_many]
    pub resources: HasMany<DatasetResource>,
}
