use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::models::{Analysis, DatasetVersion};

#[model]
pub struct AnalysisVisualization {
    pub id: u64,
    pub analysis_id: u64,
    pub dataset_version_id: Option<u64>,
    pub title: String,
    pub description: Option<String>,
    pub chart_type: String,
    pub configuration: Option<serde_json::Value>,
    pub source_url: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub analysis: BelongsTo<Analysis>,
    #[belongs_to]
    pub dataset_version: BelongsTo<Option<DatasetVersion>>,
}
