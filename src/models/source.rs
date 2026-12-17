use laravel::model::{BelongsTo, HasMany, model};
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{ArticleSource, ClaimSource, Organization, User};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, laravel::Enum)]
#[serde(rename_all = "snake_case")]
pub enum SourceKind {
    Official,
    OfficialDocument,
    NewsMedia,
    Academic,
    CitizenRecord,
    Dataset,
    Other,
}

#[model]
pub struct Source {
    pub id: u64,
    pub created_by_id: u64,
    pub organization_id: Option<u64>,
    pub title: String,
    pub publisher: Option<String>,
    pub url: Option<String>,
    pub archived_url: Option<String>,
    pub storage_path: Option<String>,
    pub kind: SourceKind,
    pub description: Option<String>,
    pub published_at: Option<Timestamp>,
    pub retrieved_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub deleted_at: Option<Timestamp>,

    #[belongs_to]
    pub created_by: BelongsTo<User>,
    #[belongs_to]
    pub organization: BelongsTo<Option<Organization>>,
    #[has_many]
    pub article_sources: HasMany<ArticleSource>,
    #[has_many]
    pub claim_sources: HasMany<ClaimSource>,
}
