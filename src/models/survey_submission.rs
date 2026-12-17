use laravel::model::{BelongsTo, HasMany, model};
use laravel::time::civil::Date;

use crate::models::{Survey, SurveyAnswer, User};

#[model]
pub struct SurveySubmission {
    pub id: u64,
    pub survey_id: u64,
    pub user_id: Option<u64>,
    pub participant_hash: Option<String>,
    pub submitted_on: Option<Date>,

    #[belongs_to]
    pub survey: BelongsTo<Survey>,
    #[belongs_to]
    pub user: BelongsTo<Option<User>>,
    #[has_many(foreign_key = "submission_id")]
    pub answers: HasMany<SurveyAnswer>,
}
