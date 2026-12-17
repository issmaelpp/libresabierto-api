use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{Article, User};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, laravel::Enum)]
#[serde(rename_all = "snake_case")]
pub enum ArticleReactionKind {
    Useful,
    Important,
}

#[model]
pub struct ArticleReaction {
    pub id: u64,
    pub article_id: u64,
    pub user_id: u64,
    pub kind: ArticleReactionKind,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub article: BelongsTo<Article>,
    #[belongs_to]
    pub user: BelongsTo<User>,
}
