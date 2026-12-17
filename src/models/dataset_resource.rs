use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::DatasetVersion;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, laravel::Enum)]
#[serde(rename_all = "snake_case")]
pub enum DatasetResourceFormat {
    Csv,
    Json,
    Xlsx,
    Pdf,
    Geojson,
    Xml,
    Other,
}

#[model]
pub struct DatasetResource {
    pub id: u64,
    pub dataset_version_id: u64,
    pub name: String,
    pub description: Option<String>,
    pub format: DatasetResourceFormat,
    pub mime_type: Option<String>,
    pub storage_path: Option<String>,
    pub download_url: Option<String>,
    pub size_bytes: Option<i64>,
    pub checksum: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub dataset_version: BelongsTo<DatasetVersion>,
}
