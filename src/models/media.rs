use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::models::User;

#[model]
pub struct Media {
    pub id: u64,
    pub uploader_id: u64,
    pub storage_path: String,
    pub mime_type: String,
    pub size_bytes: Option<i64>,
    pub alt_text: Option<String>,
    pub checksum: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub deleted_at: Option<Timestamp>,

    #[belongs_to]
    pub uploader: BelongsTo<User>,
}
