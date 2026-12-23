use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::models::{Article, Source};

#[model(table = "article_source")]
pub struct ArticleSource {
    pub id: u64,
    pub article_id: u64,
    pub source_id: u64,
    pub note: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub article: BelongsTo<Article>,
    #[belongs_to]
    pub source: BelongsTo<Source>,
}
