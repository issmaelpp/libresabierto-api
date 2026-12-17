use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::InformationRequest;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, laravel::Enum)]
#[serde(rename_all = "snake_case")]
pub enum InformationRequestDocumentKind {
    Request,
    Response,
    Appeal,
    Other,
}

#[model]
pub struct InformationRequestDocument {
    pub id: u64,
    pub information_request_id: u64,
    pub title: String,
    pub storage_path: String,
    pub mime_type: Option<String>,
    pub size_bytes: Option<i64>,
    pub received_at: Option<Timestamp>,
    pub kind: InformationRequestDocumentKind,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub information_request: BelongsTo<InformationRequest>,
}
