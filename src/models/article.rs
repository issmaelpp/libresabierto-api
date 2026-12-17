use laravel::auth::{Access, policy};
use laravel::model::{BelongsTo, BelongsToMany, HasMany, model};
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{ArticleComment, ArticleReaction, ArticleRevision, ArticleSource, Category, Media, Tag, User};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, laravel::Enum)]
#[serde(rename_all = "snake_case")]
pub enum ArticleStatus {
    Draft,
    InReview,
    Published,
    Archived,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, laravel::Enum)]
#[serde(rename_all = "snake_case")]
pub enum ArticleKind {
    News,
    Chronicle,
    Opinion,
    FactCheck,
    Investigation,
}

#[model]
pub struct Article {
    pub id: u64,
    pub author_id: u64,
    pub editor_id: Option<u64>,
    pub category_id: Option<u64>,
    pub cover_media_id: Option<u64>,
    pub title: String,
    pub slug: String,
    pub excerpt: Option<String>,
    pub body: String,
    pub kind: ArticleKind,
    pub status: ArticleStatus,
    pub published_at: Option<Timestamp>,
    pub hidden_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub deleted_at: Option<Timestamp>,

    #[belongs_to]
    pub author: BelongsTo<User>,
    #[belongs_to]
    pub editor: BelongsTo<Option<User>>,
    #[belongs_to]
    pub category: BelongsTo<Option<Category>>,
    #[belongs_to]
    pub cover_media: BelongsTo<Option<Media>>,
    #[has_many]
    pub revisions: HasMany<ArticleRevision>,
    #[has_many]
    pub comments: HasMany<ArticleComment>,
    #[belongs_to_many]
    pub tags: BelongsToMany<Tag>,
    #[has_many]
    pub sources: HasMany<ArticleSource>,
    #[has_many]
    pub reactions: HasMany<ArticleReaction>,
}

pub struct ArticlePolicy;

#[policy]
impl ArticlePolicy {
    pub fn view(user: Option<&User>, article: &Article) -> Access {
        if article.deleted_at.is_some() {
            return Access::deny_as_not_found();
        }
        if article.hidden_at.is_some() {
            return if user.is_some_and(|u| u.role.can_moderate()) {
                Access::allow()
            } else {
                Access::deny_as_not_found()
            };
        }
        if article.status == ArticleStatus::Published {
            return Access::allow();
        }
        if user.is_some_and(|u| u.id == article.author_id || u.role.can_publish_editorial()) {
            Access::allow()
        } else {
            Access::deny_as_not_found()
        }
    }

    pub fn create(user: &User) -> Access {
        if user.role.can_author_content() {
            Access::allow()
        } else {
            Access::deny("Only collaborators, editors, or administrators may create articles.")
        }
    }

    pub fn update(user: &User, article: &Article) -> Access {
        if article.deleted_at.is_some() {
            return Access::deny_as_not_found();
        }
        if article.hidden_at.is_some() {
            return if user.role.can_moderate() {
                Access::deny("Hidden articles cannot be edited.")
            } else {
                Access::deny_as_not_found()
            };
        }
        if user.role.can_publish_editorial() {
            return Access::allow();
        }
        if user.id == article.author_id {
            if matches!(article.status, ArticleStatus::Draft | ArticleStatus::InReview) {
                return Access::allow();
            }
            return Access::deny("Published or archived articles can only be edited by an editor.");
        }
        if article.status == ArticleStatus::Published {
            return Access::deny("You are not authorized to edit this article.");
        }

        Access::deny_as_not_found()
    }

    pub fn submit_for_review(user: &User, article: &Article) -> Access {
        if article.deleted_at.is_some() || article.hidden_at.is_some() {
            return Access::deny_as_not_found();
        }
        if user.id == article.author_id || user.role.can_publish_editorial() {
            Access::allow()
        } else if article.status == ArticleStatus::Published {
            Access::deny("You are not authorized to submit this article for review.")
        } else {
            Access::deny_as_not_found()
        }
    }

    pub fn publish(user: &User, article: &Article) -> Access {
        if article.deleted_at.is_some() {
            return Access::deny_as_not_found();
        }
        if article.hidden_at.is_some() {
            return if user.role.can_moderate() {
                Access::deny("Hidden articles cannot be published.")
            } else {
                Access::deny_as_not_found()
            };
        }
        if user.role.can_publish_editorial() {
            Access::allow()
        } else if article.status == ArticleStatus::Published || user.id == article.author_id {
            Access::deny("Only editors or administrators may publish or archive articles.")
        } else {
            Access::deny_as_not_found()
        }
    }

    pub fn delete(user: &User, article: &Article) -> Access {
        if article.deleted_at.is_some() {
            return Access::deny_as_not_found();
        }
        if article.hidden_at.is_some() && !user.role.is_admin() {
            return if user.role.can_moderate() {
                Access::deny("You are not authorized to delete this article.")
            } else {
                Access::deny_as_not_found()
            };
        }
        if user.role.is_admin() || (user.id == article.author_id && article.status == ArticleStatus::Draft) {
            Access::allow()
        } else if article.status == ArticleStatus::Published
            || user.id == article.author_id
            || user.role.can_publish_editorial()
        {
            Access::deny("You are not authorized to delete this article.")
        } else {
            Access::deny_as_not_found()
        }
    }

    pub fn interact(_user: &User, article: &Article) -> Access {
        if article.deleted_at.is_some() || article.hidden_at.is_some() || article.status != ArticleStatus::Published {
            Access::deny_as_not_found()
        } else {
            Access::allow()
        }
    }
}
