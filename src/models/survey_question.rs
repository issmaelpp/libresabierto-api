use laravel::model::{BelongsTo, HasMany, model};
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{Survey, SurveyAnswer, SurveyOption};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, laravel::Enum)]
#[serde(rename_all = "snake_case")]
pub enum SurveyQuestionType {
    Text,
    Textarea,
    Number,
    Boolean,
    SingleChoice,
    MultipleChoice,
    Date,
    Rating,
    Zone,
}

#[model]
pub struct SurveyQuestion {
    pub id: u64,
    pub survey_id: u64,
    pub prompt: String,
    pub help_text: Option<String>,
    pub question_type: SurveyQuestionType,
    pub required: bool,
    pub position: i32,
    pub scale_min: Option<i32>,
    pub scale_max: Option<i32>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub survey: BelongsTo<Survey>,
    #[has_many(foreign_key = "question_id")]
    pub options: HasMany<SurveyOption>,
    #[has_many(foreign_key = "question_id")]
    pub answers: HasMany<SurveyAnswer>,
}
