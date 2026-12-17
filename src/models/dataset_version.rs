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
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub dataset: BelongsTo<Dataset>,
    #[belongs_to]
    pub created_by: BelongsTo<User>,
    #[has_many]
    pub resources: HasMany<DatasetResource>,
}
