use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::models::{Analysis, DatasetVersion};

#[model]
pub struct AnalysisDatasetVersion {
    pub id: u64,
    pub analysis_id: u64,
    pub dataset_version_id: u64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub analysis: BelongsTo<Analysis>,
    #[belongs_to]
    pub dataset_version: BelongsTo<DatasetVersion>,
}
