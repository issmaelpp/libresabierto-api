use laravel::auth::{Access, Authenticatable, MustVerifyEmail, RememberToken, policy};
use laravel::hash::PasswordHash;
use laravel::mail::Address;
use laravel::model::{BelongsTo, Faker, HasMany, IntoCreate, create, factory, model};
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{Analysis, Article, Dataset, Report, ReputationEvent, Survey, SurveySubmission, Zone};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, laravel::Enum)]
#[serde(rename_all = "snake_case")]
pub enum UserRole {
    Citizen,
    Collaborator,
    Editor,
    Moderator,
    Admin,
}

impl UserRole {
    pub fn can_author_content(self) -> bool {
        matches!(self, Self::Collaborator | Self::Editor | Self::Admin)
    }

    pub fn can_publish_editorial(self) -> bool {
        matches!(self, Self::Editor | Self::Admin)
    }

    pub fn can_moderate(self) -> bool {
        matches!(self, Self::Moderator | Self::Admin)
    }

    pub fn is_admin(self) -> bool {
        matches!(self, Self::Admin)
    }
}

#[model]
#[derive(Authenticatable, MustVerifyEmail)]
pub struct User {
    pub id: u64,
    pub name: String,
    pub email: String,
    pub username: String,
    pub email_verified_at: Option<Timestamp>,
    pub role: UserRole,
    pub zone_id: Option<u64>,
    pub bio: Option<String>,
    #[default]
    pub reputation_points: i64,
    #[serde(skip)]
    pub password: PasswordHash,
    #[serde(skip)]
    pub remember_token: Option<RememberToken>,
    pub suspended_at: Option<Timestamp>,
    pub anonymized_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub deleted_at: Option<Timestamp>,

    #[belongs_to]
    pub zone: BelongsTo<Option<Zone>>,
    #[has_many(foreign_key = "author_id")]
    pub articles: HasMany<Article>,
    #[has_many(foreign_key = "owner_id")]
    pub datasets: HasMany<Dataset>,
    #[has_many(foreign_key = "creator_id")]
    pub surveys: HasMany<Survey>,
    #[has_many]
    pub survey_submissions: HasMany<SurveySubmission>,
    #[has_many(foreign_key = "author_id")]
    pub analyses: HasMany<Analysis>,
    #[has_many]
    pub reputation_events: HasMany<ReputationEvent>,
    #[has_many(foreign_key = "reporter_id")]
    pub reports: HasMany<Report>,
}

impl From<&User> for Address {
    fn from(user: &User) -> Self {
        Address::new(&user.email).with_name(&user.name)
    }
}

pub struct UserPolicy;

#[policy]
impl UserPolicy {
    pub fn view_profile(_viewer: Option<&User>, target: &User) -> Access {
        if target.deleted_at.is_none() {
            Access::allow()
        } else {
            Access::deny_as_not_found()
        }
    }

    pub fn update_role(actor: &User, target: &User) -> Access {
        if target.deleted_at.is_some() {
            return Access::deny_as_not_found();
        }
        if actor.role != UserRole::Admin {
            return Access::deny("Only administrators may change user roles.");
        }
        if actor.id == target.id {
            return Access::deny("You cannot change your own role.");
        }
        if target.anonymized_at.is_some() {
            return Access::deny("Cannot change the role of an anonymized account.");
        }

        Access::allow()
    }

    pub fn anonymize(actor: &User, target: &User) -> Access {
        if target.deleted_at.is_some() {
            return Access::deny_as_not_found();
        }
        if actor.id == target.id || actor.role == UserRole::Admin {
            Access::allow()
        } else {
            Access::deny("You are not authorized to anonymize this account.")
        }
    }
}

#[factory(User)]
pub struct UserFactory;

impl UserFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<User> {
        create!(User {
            name: fake.name(),
            email: fake.unique().email(),
            username: fake.unique().user_name(),
            email_verified_at: laravel::now(),
            role: UserRole::Citizen,
            password: "password",
        })
    }

    pub fn unverified(self) -> Self {
        self.state(|user, _| user.email_verified_at(None::<Timestamp>))
    }

    pub fn with_role(self, role: UserRole) -> Self {
        self.state(move |user, _| user.role(role))
    }

    pub fn suspended(self) -> Self {
        self.state(|user, _| user.suspended_at(Some(laravel::now().timestamp())))
    }

    pub fn anonymized(self) -> Self {
        self.state(|user, _| user.anonymized_at(Some(laravel::now().timestamp())))
    }
}
