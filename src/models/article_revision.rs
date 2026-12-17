use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::models::{Article, User};

#[model]
pub struct ArticleRevision {
    pub id: u64,
    pub article_id: u64,
    pub editor_id: u64,
    pub title: String,
    pub body: String,
    pub change_summary: Option<String>,
    pub is_correction: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub article: BelongsTo<Article>,
    #[belongs_to]
    pub editor: BelongsTo<User>,
}
